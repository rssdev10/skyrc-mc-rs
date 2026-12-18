# Packaging Assets

This directory contains auxiliary files used to assemble portable release artifacts.

- `common/` holds files included in more than one operating system package.
- `linux/` holds Linux-specific packaging notes.
- `macos/` holds macOS bundle metadata such as the `Info.plist` template.
- `windows/` holds Windows-specific packaging notes.

The release workflow in `.github/workflows/release.yml` consumes these files directly.

## Local macOS build

`macos/create_app_bundle.sh` packages a binary that is already built; it does not run cargo.
From the repository root:

```bash
cargo build --release -p charger-controller
./packaging/macos/create_app_bundle.sh --release --dmg --output-dir target/macos
open "target/macos/MC5000 Charger Controller.app"
```

This writes `target/macos/MC5000 Charger Controller.app` and `MC5000Charger.dmg` for the
Mac's own architecture. The disk image shows the app next to a link to Applications: open it and
drag the app there to install. Without `--output-dir` both go to the repository root; without
`--release` the script takes `target/debug/charger-controller`. Other options:

- `--version <x.y.z>`: the bundle version; defaults to the workspace version in `Cargo.toml`.
  A leading `v` is dropped, so a release tag can be passed as is.
- `--binary-path <path>`: another binary, e.g. one built for the other architecture with
  `cargo build --release -p charger-controller --target x86_64-apple-darwin`
  (`rustup target add x86_64-apple-darwin` first), found in
  `target/x86_64-apple-darwin/release/charger-controller`.

The bundle is not signed, so Gatekeeper may block it on another Mac; see
`macos/README-unsigned.txt`. The release workflow renames the disk image to
`skyrc-mc5000-charger-controller-macos-<arch>.dmg`.
