---
name: commit
description: Prepare a Conventional Commit for Tuner. Use when asked to commit changes or draft a commit subject or squash-merge PR title.
---

# Commit changes

1. Inspect `git status --short` and `git diff --cached`. Stage only the files in scope if asked to commit. Review the staged diff before committing.
2. Write `type(scope): description` with an optional scope and a short description of what changes. Classify by the effect on users, not by the implementation: use `feat` for new functionality, `fix` for a user-facing correction (including UI and interaction corrections), and `perf` for a performance improvement. For example, use `fix(android): remove redundant Rhythm sheet Done button`, not `refactor(android): …`. Use `refactor` only for internal changes that preserve user-visible behavior. For other changes, choose the matching type: `build`, `chore`, `ci`, `docs`, `revert`, `style`, or `test`. Release Please does not propose a bump for `refactor`, `build`, or `chore` alone.
3. For a breaking change, add `!` before `:` (for example, `feat(audio)!: change playback controls`). Explain what breaks and how to migrate in a `BREAKING CHANGE:` footer when committing, or in the PR description when drafting a squash-merge PR.
4. Commit only when asked. Write the proposed commit message to a temporary file and run `.githooks/commit-msg` with that file as its argument before committing. This works even when the hook is not installed. Fix any validation failure and do not disable or bypass any installed Git hooks. Use the same subject format for PR titles.
