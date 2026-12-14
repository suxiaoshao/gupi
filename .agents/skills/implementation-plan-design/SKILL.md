---
name: implementation-plan-design
description: Design or review substantial Gupi changes, explain differences from a reference, and prepare an engineering handoff across components or owners. Also use for organizing review material and reconciling development topics before release. Routine fixes need no standalone plan.
---

# Gupi implementation plans

Match the requested stage. A visual review can settle the interaction while the implementation boundary remains open. Record what was accepted, what is still proposed and what needs evidence. Continue in the existing task document. A stage label does not authorize development, delegation or publication.

## Product design

Describe the user’s task, the visible outcome and important failure or recovery paths. Preserve confirmed behavior when adding engineering detail.

For a named reference, check its source at the selected revision. Separate component defaults, theme choices and individual examples. Explain each material difference next to the decision, including its effect on the user and the evidence or constraint behind it. Identify deliberate product choices and limitations of a prototype. Flag unexplained drift for correction instead of inventing a rationale.

## Engineering design

Check current callers, locked APIs and relevant project guides. Name the owning crate, module, visibility and existing behavior to reuse or replace. When another caller depends on an interface, show its proposed types, inputs, events and a realistic call site. Distinguish new signatures from verified APIs. Explain who owns durable state, identity and effects across updates, cancellation or teardown where relevant.

## Development handoff

A handoff is ready when implementers can wire the actual callers without choosing product behavior, shared contracts or ownership for themselves. State any remaining blocker. For an uncertainty that can be tested independently, give the smallest experiment, observable pass condition and what changes if it fails.

For parallel work, assign shared files and integration points to one owner each. Give the dependency order, old paths to retire and focused checks at real entry points. Identify the distinction between checks already run and checks still proposed. Leave private implementation details to the implementer.

Use the [optional outline](references/plan-template.md) when it helps. For local material, release reconciliation and cleanup, use the [documentation workflow](references/documentation-layout.md).
