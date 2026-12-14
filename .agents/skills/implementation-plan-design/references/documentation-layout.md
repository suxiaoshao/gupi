# Gupi documentation workflow

## Local review material

Follow [project conventions](../../../../AGENTS.md#文档与技能) for paths and cleanup. Use the target release from the task or milestone. The manifest may still name the previous release. If the target is unknown, use `build/Work/unassigned/<slug>/` until the release is known.

Reuse the task's Markdown file. Keep any HTML prototype and raw evidence beside it. Preserve the user's originals and check relative resources when moving them. Keep the published index independent of local files.

## During implementation

Update the [owning topic](../../../../docs/dev/README.md) when an important contract changes. Link to the implementation. Keep actual behavior distinct from approved proposals. Update both product guides when user instructions change.

## Release reconciliation

Use the [release checklist](../../../../docs/releasing.md#review-the-release-scope) for timing and cleanup. Compare the release diff, local work and existing topics. Classify each finding once.

| Finding | Destination |
| --- | --- |
| Implemented behavior or operational contract | [Development topic](../../../../docs/dev/README.md) |
| Material, unimplemented work | [Roadmap](../../../../docs/roadmap.md) |
| Implemented behavior with incomplete evidence | [Verification limits](../../../../docs/dev/engineering/verification.md) |
| Useful dated investigation or measurement | [History](../../../../docs/history/README.md) with a stable source revision |

Check links, anchors, code paths, versions and the proposed Git diff. Leave superseded drafts and private evidence local until cleanup is authorized.
