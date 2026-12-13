---
name: implementation-plan-design
description: Plan or review substantial Gupi changes, organize local issue designs and prototypes, and reconcile implemented behavior with development topics before release. Routine edits need no standalone plan.
---

# Gupi implementation plans

Start with the requested stage. For a consequential choice, explain the outcome, owners, tradeoffs, affected behavior, implementation order and checks that would demonstrate success. Verify the current source, locked dependencies and relevant project guidance. Resolve routine implementation details during development. A plan or a material awaiting verification does not authorize implementation, publication, or deletion.

Use the [documentation layout](references/documentation-layout.md) when preparing a design, moving review material, or consolidating a release. Keep per-task plans, interactive HTML and raw evidence in the ignored version directory. Reuse the current task folder. For a short decision a paragraph may suffice. The [optional outline](references/plan-template.md) is available for larger work.

After a decision, update the local design in place. During implementation, test the affected behavior and update the relevant topic when an important contract changes. Keep actual validation separate from intended behavior. Report any blocker or untested environment without enlarging the requested stage.

Before release, reconcile this version's tasks with the code and durable topics. Retain local materials through the review. Leave issue and PR tracking to GitHub.
