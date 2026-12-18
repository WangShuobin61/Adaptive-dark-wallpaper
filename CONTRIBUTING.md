# Build and contribute

Use Windows x64, the stable Rust MSVC toolchain, Windows SDK with rc.exe and fxc.exe, Visual Studio C++ x64 Build Tools and Python 3.11+. Development was tested with Rust 1.100.1 and Windows SDK 10.0.26100. Run from the project root in an x64 Developer PowerShell.

```powershell
cargo fmt --all --check
cargo clippy --locked --release --workspace --all-targets -- -D warnings
cargo test --locked --workspace --release
.\scripts\Build.ps1
```

Build.ps1 sets the Windows target and static CRT flags for the current shell. Lite and the Full worker use the size-optimized worker profile. Full UI uses the release profile. Run the EXE pair from dist/Full, or run Lite from dist/Lite. Do not overwrite a running copy. Use -Offline after fetching all Windows dependencies, or -LiteOnly for the standalone worker and task scripts.

Build.ps1 verifies checksums, archive contents, x64 GUI executables and local build paths. To repeat verification, run `python -X utf8 scripts/Verify.py` (add `--lite` for a Lite-only build).

The optional Enter-Dev.ps1 is a convenience for the original developer's project-local toolchain. It is unnecessary on a standard machine. The repository does not ship SDK or compiler binaries.

Test changes with both system modes and both languages. Verify that switching system appearance updates the wallpaper, application-only appearance changes do not wake a redundant wallpaper write, closing the UI leaves a single worker, and temporary overrides expire. Exercise both startup registration and rollback in an isolated test account. Avoid running test instances over a personal login task.

Do not commit task exports, binaries, custom wallpapers, paths, coordinates or diagnostic output. Include the Windows build, reproduction steps and a minimal redacted configuration when reporting issues.

## Stable releases

Run `python -B -m unittest discover -s scripts -p "test_release*.py"` before release. From a clean main branch synced to both sites, `python scripts/ReleaseCI.py tag` pushes both stable tags and triggers publication. The trusted main-branch workflow uses the single Windows tag build, publishes both editions to both hosts and verifies every attachment. Manual workflow dispatch checks credentials and existing downloads without publishing. See the [release checklist and recovery instructions](docs/releases.md).
