---
name: gpui-form
description: Implement or review gpui-form editing sessions, native bindings, validation and saves.
---

# GPUI Form

One [Form](https://github.com/suxiaoshao/gpui/blob/25a40989af5ea814d5ef33e80e1c75765f154ead/crates/gpui-form/docs/guide.md) owns the editing session, including unresolved drafts after controls unmount. Submit its prepared snapshot and apply save results only while its version is current. Make draft loss explicit on reset or replacement.

- [Bindings](https://github.com/suxiaoshao/gpui/blob/25a40989af5ea814d5ef33e80e1c75765f154ead/crates/gpui-form-gpui-component/docs/guide.md) leave interaction state with native controls. For independent edits to a shared field, `EditResult::update` transforms the latest value. `Parsed` replaces the whole field.
- Validate and target issues against the same request snapshot. Dynamic paths identify occurrences, so a reused index may point to a different item.

See the [macro guide](https://github.com/suxiaoshao/gpui/blob/25a40989af5ea814d5ef33e80e1c75765f154ead/crates/gpui-form-macros/docs/guide.md) for schema changes and [internal contracts](https://github.com/suxiaoshao/gpui/blob/25a40989af5ea814d5ef33e80e1c75765f154ead/.agents/skills/gpui-form/references/contracts.md) for custom bindings or lifecycle changes.
