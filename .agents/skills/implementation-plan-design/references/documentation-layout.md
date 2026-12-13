# Gupi documentation lifecycle

## During development

Read the [development index](../../../../docs/dev/README.md) and the nearest topic first. Use the target release from the task or milestone. A manifest can still name the previous release. When the target is unknown, keep a descriptive task directory under `build/Work/unassigned/` and place it with the release when known.

Use `build/Work/v<version>/<issue>-<slug>/` for local plans, prototypes, screenshots, investigation and validation. Without an issue, use the slug alone. Keep related issues in one directory when they share one decision. Start with one Markdown document. Add a local HTML preview when useful for review. Keep its resources and links working if moved. Preserve the user's originals, including hand-edited files.

The entire task folder stays out of Git. A confirmed design is still a design until the corresponding behavior exists. Do not add a per-issue directory to the published development index, link from tracked files to local material, or remove the task folder on merge.

## During implementation

Update the owning topic with important changes to interfaces, product behavior, persistence or operational rules in the same change. Describe the current contract and link to its implementation. Keep implementation details in the owning crate when that is where readers need them. Update the bilingual product guides together when user instructions change. Link any new long-lived topic from the index.

## Before release

Use the version's documentation and code cleanup issue. Check for an existing one before creating another when issue work is authorized. Compare the previous release, actual code changes, work folders and existing topics. Identify shipped changes, superseded proposals, retained decisions and material validation limits. Agree on code removal scope separately from documentation work.

- Consolidate current facts by capability in [development topics](../../../../docs/dev/README.md). Keep one authoritative location and link from other views.
- Put important outstanding work in the [roadmap](../../../../docs/roadmap.md), and verification gaps for implemented capabilities in [verification](../../../../docs/dev/engineering/verification.md).
- Keep only useful dated investigations or measurements in [history](../../../../docs/history/README.md). Use stable revisions for historical references. Leave private logs, machine paths and one-off review artifacts local.
- Check links, anchors, source paths, dependency versions and stale descriptions. Review the proposed Git diff for accidental local artifacts or unrelated edits. The [release guide](../../../../docs/releasing.md) covers packaging and distribution.

## After release

List cleanup candidates with their paths, sizes, reasons and exclusions. Preserve unresolved investigations and material used by other work. Delete only the user-approved scope. A merged PR or versioned folder does not itself authorize cleanup.
