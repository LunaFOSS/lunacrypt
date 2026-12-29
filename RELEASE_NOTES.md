# LunaCrypt 0.6.1

LunaCrypt now requires **Rust 1.89 or newer** to build from source. Downloaded
executables still run without Rust. The vault formats, filename rules, library
API, and CLI commands are unchanged. Existing vaults need no migration.

## Dependency updates

- Updated `sha2` to 0.11.3, which includes a fix for loading SHA-256 constants
  on ARM64. Updated `aes` to 0.9.4 to use VAES instructions on supported x86
  processors.
- Updated dependencies for CPU feature detection, random number generation,
  memory locking, and filesystem operations.
- Updated `nix` to 0.32.0 for Android file locking and `rpassword` to 8.0.0 for
  CLI password prompts.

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
