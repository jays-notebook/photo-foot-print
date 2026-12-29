# Security maintenance

The application processes one local JPEG at a time on macOS and Windows 10/11
x64. The
WebView uses local application assets with CSP enabled. Photo I/O stays in
Rust; filesystem and shell plugins are not exposed to the frontend. Keep
these boundaries when updating dependencies.

Windows uses system Evergreen WebView2. Its custom thumbnail/tile image
origins are explicitly allowed in CSP; arbitrary HTTP origins, filesystem
access and shell permissions are not added. Native save confirmation accepts
only the raw explicit Save button result; dismissal and dialog errors never
approve a write.

## EXIF input validation

Before little_exif decodes the EXIF APP1 payload, the TIFF preflight checks
field lengths and offsets, nested EXIF/GPS/Interop directories, and embedded
thumbnail/strip ranges. It rejects repeated directory references (including
shared directories), more than 64 directories, nesting of 8 or more, more
than 4,096 entries, and a weighted 4 MiB decoding budget. The budget accounts
for repeated data and conversion overhead; it is not an exact process-memory
limit. Unusually complex metadata may therefore be rejected even if another
reader accepts it. Errors during save leave the original photo intact.

The workspace pins `little_exif` to [upstream commit 1ca486b](https://github.com/TechnikTobi/little_exif/commit/1ca486bc44ab134861672faf5f0abc2fe3fba22c).
The crates.io release 0.6.23 requires `quick-xml` 0.37.5. The pinned revision
uses 0.41.0, which fixes [RUSTSEC-2026-0194](https://rustsec.org/advisories/RUSTSEC-2026-0194.html)
and [RUSTSEC-2026-0195](https://rustsec.org/advisories/RUSTSEC-2026-0195.html).
It also replaces the unmaintained `paste` crate with `pastey`.

Pin an exact crates.io release once it includes these changes. The preflight
follows the decoder's semantics, so review `tiff_preflight.rs` and run the
scanner gates before changing the pin. MakerNotes remain opaque, and the
application has no DSLR-specific support.

## Dependency checks

Use the committed Rust toolchain and a supported Node version (see
`package.json`). Install the audit tool once, then run the same policy as CI:

```sh
cargo install cargo-audit --version 0.22.2 --locked
make audit
```

On Windows PowerShell, run the same commands directly without GNU make:

```powershell
npm audit --omit=dev
npm audit --audit-level=moderate
cargo audit
```

GitHub Actions runs these checks on pull requests, main pushes, and weekly.
Dependabot checks Cargo, npm, and GitHub Actions weekly. Actions are pinned to
commit hashes and run with read-only repository permissions. These workflows
do not require or upload private photo fixtures.

- npm fails on any runtime advisory and on moderate or higher severity across
  the full tree. Review low-severity development findings in the output.
- `cargo audit` checks the entire lockfile without advisory exceptions. Any
  vulnerability fails CI. Warnings remain visible for review.

## Rust warnings reviewed on 2026-12-29

The lockfile includes two unmaintained crates,
[`chrono`](https://rustsec.org/advisories/RUSTSEC-2026-0543.html) and
[`proc-macro-error`](https://rustsec.org/advisories/RUSTSEC-2024-0370.html),
and an [iterator safety issue in `glib`](https://rustsec.org/advisories/RUSTSEC-2024-0429.html).
All three are absent from the dependency trees for macOS (arm64 and x86_64)
and Windows (x64). Check for upstream replacements and reassess these
warnings before adding another target.

## Upgrade verification

Run frontend checks/tests/build, Rust workspace tests, rustfmt, Clippy with
warnings denied, a local macOS Tauri build, and the Windows native CI described
in [WINDOWS.md](WINDOWS.md). For EXIF parsing/writing
changes, also run `make test-gate` and `make test-fault` with the local scanner
fixtures described in [FIXTURES.md](FIXTURES.md). An unavailable fixture is a
missing check, not a passing gate.
