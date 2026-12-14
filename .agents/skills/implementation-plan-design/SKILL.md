---
name: implementation-plan-design
description: Design or review substantial Gupi changes, including reference comparisons and engineering handoffs.
---

# Gupi design decisions

Build on the [existing task material](../../../AGENTS.md#文档与技能). Make the user-visible outcome and any open decisions clear. Preserve what the user already approved.

When following a reference, explain meaningful differences using its actual behavior and Gupi’s needs. Flag unexplained differences for review.

For a development handoff, could someone implement and verify the change without guessing product behavior, the owning crate or a shared interface? Use real callers to clarify uncertain boundaries. Leave internal choices to the implementer.
