---
name: gpui-app-development
description: Decide where Gupi behavior belongs across the app shell, capability crates and GPUI Kit.
---

# Gupi integration

Use the [capability boundaries](../../../docs/dev/engineering/architecture.md) and the locked Kit API to evaluate a change. Product-specific compositions can live in Gupi. For a reusable gap or a Kit defect, explain the tradeoffs of fixing it upstream and any local alternative.

- Load saved preferences before rendering dependent UI to avoid a flash of defaults.
- A catalog refresh changes available options without changing the user's selection. Form owns edits, native controls own focus and interaction, and bindings handle feedback between them.
- Editor and Markdown syntax colors come from `app-theme`. Theme changes should recolor existing content without reparsing. Gradient surfaces use token backgrounds.
