# GPUI 0.3.0 accessibility backport

This directory contains the [crates.io GPUI 0.3.0 release](https://crates.io/crates/gpui/0.3.0), licensed under [Apache 2.0](LICENSE-APACHE). The archive SHA-256 is `92c8921628e3982138048a3f759d156040a440ca299c99977a8472e4c311035c`. Its [Cargo provenance](.cargo_vcs_info.json) records upstream commit `531fd5df2f7fb9c6f8406f885c5254dfa5755ba9`.

[Backport patch](backport-423.patch) contains all Rust changes from [GPUI PR #423](https://github.com/zed-industries/gpui/pull/423), merged in [e24c88230c900288cbb14a6f0cbfa10be6a475d6](https://github.com/zed-industries/gpui/commit/e24c88230c900288cbb14a6f0cbfa10be6a475d6). The backport omits the release-note hunk and the rollback of NativeView hitboxes introduced after 0.3.0. It retains the upstream accessibility tests and marks the five modified Rust files. Run `git apply --no-index /absolute/path/to/backport-423.patch` from a freshly extracted 0.3.0 crate to reproduce the Rust changes.

The Cargo-normalized manifest omits example targets. This snapshot omits the published examples and their media except for the EXIF image fixture used by a library test. It also omits the unused standalone font fixture and generator, and the crate's own lockfile. The Gupi workspace lockfile resolves its dependencies. Gupi's regression `shell_find_reveals_matches_in_collapsed_and_scrolled_output` drives search with accessibility active and verifies the matched text is in view.

When a compatible GPUI release includes #423, remove this directory, the root Cargo patch and workspace exclusion, and the matching bundled notice. Update the workspace lockfile and verify Shell output search with accessibility active, workspace tab dragging, and locked workspace checks.
