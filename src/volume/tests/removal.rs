use super::{TEST_CIPHERS, TestPath, create_test_vault_with_cipher, password};
use crate::{
    VaultError, Volume,
    volume::metadata::{METADATA_COPY_COUNT, SnapshotWritePhase, inject_snapshot_failure},
};

#[test]
fn remove_many_commits_overlapping_subtrees_and_files_once() {
    for cipher in TEST_CIPHERS {
        let backing = TestPath::file("remove-many");
        let mut volume = create_test_vault_with_cipher(&backing.path, cipher);
        volume.add_file("docs/sub/a", b"a").unwrap();
        volume.add_file("docs/b", b"b").unwrap();
        volume.add_file("other", b"other").unwrap();
        volume.add_file("docs-old/keep", b"keep").unwrap();
        let reader = volume.open_file_reader("docs-old/keep").unwrap();
        let before = volume.info().unwrap();

        volume
            .remove_many(&["docs/sub/a", "other", "docs", "docs/sub"], true)
            .unwrap();
        let after = volume.info().unwrap();
        assert_eq!(after.metadata_generation, before.metadata_generation + 1);
        assert_eq!(
            after.free_space,
            before.free_space + 3 * u64::from(before.chunk_size)
        );
        assert_eq!(after.file_count, 2);
        assert!(matches!(
            reader.read_at(0, &mut [0; 1]),
            Err(VaultError::ReaderRevoked(_))
        ));
        drop(volume);

        let mut reopened =
            Volume::open_container_read_only(&backing.path, &password(b"test password")).unwrap();
        assert!(!reopened.info().unwrap().redundancy_degraded);
        for path in ["docs", "docs/sub", "docs/sub/a", "docs/b", "other"] {
            assert!(reopened.stat(path).is_err());
        }
        assert_eq!(
            reopened.extract_file("docs-old/keep").unwrap().as_slice(),
            b"keep"
        );
        for paths in [&[][..], &["docs-old/keep"]] {
            assert!(matches!(
                reopened.remove_many(paths, false),
                Err(VaultError::ReadOnly)
            ));
        }
    }
}

#[test]
fn remove_many_validates_the_whole_selection_before_revoking_readers() {
    for cipher in TEST_CIPHERS {
        let backing = TestPath::file("remove-many-validation");
        let mut volume = create_test_vault_with_cipher(&backing.path, cipher);
        volume.add_file("dir/file", b"data").unwrap();
        volume.mkdir("empty").unwrap();
        let before = volume.info().unwrap();
        let reader = volume.open_file_reader("dir/file").unwrap();

        volume.remove_many(&[], false).unwrap();
        for (paths, recursive) in [
            (["empty", "../file"], true),
            (["dir", "dir/missing"], true),
            (["dir/file", "dir/file"], false),
            (["dir/file", "dir"], false),
        ] {
            assert!(matches!(
                volume.remove_many(&paths, recursive),
                Err(VaultError::FileError(_))
            ));
        }
        assert_eq!(volume.info().unwrap(), before);
        let mut buffer = [0; 4];
        assert_eq!(reader.read_at(0, &mut buffer).unwrap(), 4);
        assert_eq!(&buffer, b"data");

        volume.remove_many(&["dir/file", "empty"], false).unwrap();
        assert_eq!(
            volume.info().unwrap().metadata_generation,
            before.metadata_generation + 1
        );
        assert!(volume.stat("dir").unwrap().is_directory);
        assert_eq!(volume.info().unwrap().file_count, 1);
    }
}

#[test]
fn interrupted_batch_removal_recovers_all_or_none_of_the_files() {
    for cipher in TEST_CIPHERS {
        for failed_copy in 0..METADATA_COPY_COUNT {
            let backing = TestPath::file("remove-many-interrupted");
            let mut volume = create_test_vault_with_cipher(&backing.path, cipher);
            volume.add_file("a", b"a").unwrap();
            volume.add_file("b", b"b").unwrap();
            let first_chunk = volume.catalog.find("a").unwrap().start_chunk;
            let free_before = volume.allocator.free_chunks();
            let first_copy = (volume.metadata_generation + 1) as usize % METADATA_COPY_COUNT;
            let _failure = inject_snapshot_failure(failed_copy, SnapshotWritePhase::PublishingHead);
            assert!(matches!(
                volume.remove_many(&["a", "b"], false),
                Err(VaultError::CommitUncertain(_))
            ));
            assert!(matches!(
                volume.remove_many(&[], false),
                Err(VaultError::Poisoned(_))
            ));
            assert_eq!(volume.allocator.free_chunks(), free_before);
            drop(volume);

            let mut recovered =
                Volume::open_container(&backing.path, &password(b"test password")).unwrap();
            assert!(!recovered.info().unwrap().redundancy_degraded);
            if failed_copy == first_copy {
                assert_eq!(recovered.extract_file("a").unwrap().as_slice(), b"a");
                assert_eq!(recovered.extract_file("b").unwrap().as_slice(), b"b");
            } else {
                assert_eq!(recovered.info().unwrap().file_count, 0);
                assert_eq!(recovered.allocator.free_chunks(), free_before + 2);
                recovered.add_file("reuse", &[1; 4097]).unwrap();
                assert_eq!(
                    recovered.catalog.find("reuse").unwrap().start_chunk,
                    first_chunk
                );
            }
        }
    }
}
