---
name: gpui-computer-use-debugging
description: Reproduce or verify GPUI desktop behavior when runtime evidence is needed for the requested task.
---

# GPUI Computer Use Debugging

Choose a current local build and confirm the attached process belongs to it. Use `cargo run` or an existing matching build for ordinary UI work; use `cargo run -p xtask --locked -- bundle` outside Nix when testing packaging, bundled resources or OS launch behavior. Use a separate native target directory after Nix builds; see `docs/releasing.md`. With `cua_repl`, select the intended app path; bundle ID alone cannot distinguish installed and local copies. For Computer Use, operate only the app launched by `cargo xtask gallery` with the fixed bundle ID `top.sushao.gupi.ui-gallery`, and do not create, copy, or rename an app or change its bundle ID.

Real user data, credentials and live external operations need authorization. Gupi galleries are launched with `cargo run -p xtask --locked -- gallery ui` and `cargo run -p xtask --locked -- gallery runtime`; fixtures live in `tests/fixtures/`.

Reproduce the reported behavior or check the primary path needed for delivery. Use accessibility state for control behavior and screenshots for visual claims. Tool capture failures establish a limitation, not an application defect.

After a fix, repeat the affected scenario and stop when it passes. Report the observed result and any limitation material to the task; no full UI or packaging sweep is implied.
