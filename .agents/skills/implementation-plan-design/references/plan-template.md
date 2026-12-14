# Optional plan outline

Use the sections needed for this decision. A short change can fit in a paragraph.

## Product decision

What should the user be able to do? What remains unchanged? Which decisions are confirmed, and which are open?

If following a reference, link the revision and compare only meaningful choices.

| Reference behavior and source | Gupi behavior | Reason, tradeoff and how to verify |
| --- | --- | --- |
| Default, theme or example | What the user will see | Product need, measured constraint or unresolved difference |

## Engineering decision

- Identify the owning crate, module, visibility, existing callers and the alternative that matters.
- Sketch the shared interface and a call from the real host. Mark proposed names clearly. Show which state the caller supplies and which changes the component requests.
- Explain the lifetime of identity, data and side effects through the relevant transitions. Include migration and compatibility when they affect callers or stored data.

## Handoff and evidence

List work in dependency order. For multiple owners, identify the interface they share, who edits each shared file and when the old path can be removed.

Describe the user-visible failure each check guards against. Specify the entry point, input and observable result. Separate baseline evidence, unverified risks and checks to run after integration. Name the decision that would change if a risk materializes.

Conclude with readiness for the requested stage and any remaining product or contract decision. Update the owning development topic once the behavior ships in code.
