# LunaCrypt 0.6.0

Applications can now remove several files and folders in one catalog update
with `Volume::remove_many`. For example, removing 100 files in one call
saves each catalog copy once instead of 100 times.

```rust
vault.remove_many(&["notes/old.txt", "drafts"], true)?;
```

The second argument allows recursive removal of nonempty folders. LunaCrypt
checks every path before saving. A missing, invalid, or repeated path leaves
the vault unchanged. Selecting a folder and one of its children together
removes the child once.

The batch shares one catalog generation. If a save returns `CommitUncertain`,
close and reopen the vault to check whether the whole batch took effect before
retrying. Both catalog copies must be saved before freed space can be reused.
Removing entries does not securely erase their old encrypted contents.

## Compatibility and upgrading

- The vault formats, CLI commands, and existing `Volume::remove` signature are
  unchanged. Existing vaults need no migration.
- To use batch removal, update your application's LunaCrypt dependency to
  v0.6.0 and replace repeated `remove` calls with one `remove_many` call.
- Building from source requires Rust 1.87 or newer. Downloaded executables run
  without Rust.

## Downloads

| Archive target | Build and test environment |
| --- | --- |
| `x86_64-unknown-linux-gnu` | Ubuntu 22.04. Requires glibc 2.35 or newer. |
| `x86_64-pc-windows-msvc` | Windows Server 2022. |
| `x86_64-apple-darwin` | macOS 15, Intel. |
| `aarch64-apple-darwin` | macOS 15, Apple Silicon. |

Extract the archive and run `./lunacrypt --help`, or `.\lunacrypt.exe --help` in
PowerShell. These executables are unsigned. Each archive includes documentation,
the GPLv3 license, and dependency notices. The source archive includes the code,
build scripts, and vendored dependencies for this version.

Each download has a matching `.sha256` file. On Linux, check it with
`sha256sum --check <archive>.sha256`; on macOS, use
`shasum -a 256 --check <archive>.sha256`. In PowerShell, use
`Get-FileHash <archive> -Algorithm SHA256` and compare it with the checksum file.

## Things to know

The vault's file-data and catalog capacities are fixed when it is created.
Headers and catalogs have recovery copies. `verify` detects damaged file
contents. Keep backups to restore them.

Changing the password or Argon2id settings keeps the same master key. Older
vault copies still open with their previous password. If the master key is
exposed, transfer the contents into a new vault with a new key.

Opening a vault requires the OS to lock its key memory. The library wipes
passwords, decrypted file contents, and catalog buffers when released. Those
buffers use ordinary memory that the OS can swap. LunaCrypt has yet to undergo
an independent security audit.

See `README.md` for usage and `SECURITY.md` for the protections and their limits.
