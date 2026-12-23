---
name: merge
description: >-
  Squash-merge requested Tuner changes into main through GitHub. Invoke only
  when the user explicitly requests merging, not for review, preparation,
  passing checks, or skill installation.
disable-model-invocation: true
metadata:
  delta-action: land
---

# Merge Tuner changes

An explicit merge request, including `/merge`, authorizes merging the identified change. Proceed without asking again whether to merge. Stop for unclear scope, unmet requirements, or unsafe operations.

## Prepare the change

1. Confirm the destination is `alasdair-cooper/tuner` on GitHub and the target is `main`. Verify `origin` is the publication remote (not the local checkout backlink), GitHub CLI authentication and access, and live repository and branch rules, including squash availability, required reviews, checks, branch freshness, signing, and any merge queue. Do not change settings or bypass rules. Stop if applicable requirements cannot be established.
2. Inspect the current branch, staged, unstaged and untracked changes, the diff against current `origin/main`, and any existing PR. Identify the exact change to merge; ask if the intended scope is unclear. Use or create a topic branch. Prepare any in-scope uncommitted work there and keep unrelated changes out of the commit and PR. Do not discard or overwrite local work or publish unrelated commits; isolate the change in a separate checkout if needed, or stop if it cannot be safely separated.
3. For any needed commit and the squash PR title, follow [the commit skill](../commit/SKILL.md) and the commit conventions in `README.md` (“Commit conventions”), including breaking-change notes where applicable. Local hook installation is optional, not a setup or merge prerequisite. Validate the proposed PR title with `.githooks/commit-msg` using a temporary file, just as CI does.
4. If the topic conflicts with `main` or must be brought up to date, integrate current `origin/main` on the topic branch without rewriting published history. Resolve conflicts only when the intended result is clear and unrelated work is preserved. Otherwise stop and report the conflicting files and decisions needed. Review the resulting diff and rerun affected checks on the updated revision.

## Verify and publish

Complete applicable setup before validation. Use the versions and tool selection in `mise.toml` (`[tools]`), following `README.md` (“Web client” and “Setup”). Review any changed tool configuration before trusting it. If Android SDK licenses still need acceptance, have the user review and accept them during setup; do not auto-accept. Give builds, tests and restores at least 20 minutes before timing them out.

- Rust changes: `mise run check` and `mise run test` (`mise.toml`, `[tasks.check]` and `[tasks.test]`).
- Web changes, including shared changes affecting the browser: `mise run web-build` (`mise.toml`, `[tasks.web-build]`, `[tasks.web-setup]` and `[tasks.web-bindings]`). This builds the WASM bindings, installs locked web dependencies, type-checks, and builds the site.
- Android changes, including shared changes affecting Android: `mise run android-check` (`mise.toml`, `[tasks.android-check]`). For changes needing device coverage, also use `mise run android-test` when a compatible device or emulator is available (`mise.toml`, `[tasks.android-test]`; `README.md`, “Validation”). Report unavailable device coverage as unverified, not passed. If required coverage is unavailable, stop.

Keep local verification proportional to the change. Stop on setup or validation failures; do not substitute a weaker check for a required one.

Push only the scoped topic branch to `origin` and open or reuse its PR against `main` using `gh`. For a Release Please PR, preserve its release notes, ensure `versionName` matches the Release Please manifest, and increment `versionCode` exactly once relative to `main` for the `versionName` change (`README.md`, “Android release proposals”; `.github/workflows/commit-title.yml`, `android-version`).

Before merging, confirm the PR diff, title, base, and exact head SHA. Verify successful **Conventional PR title** and **Android release version** checks for that revision and the current PR title (`.github/workflows/commit-title.yml`), regardless of whether GitHub marks them required. Verify every additional required check and review under the live rules, including the tested base or merge result where required. A pending, failing, missing, stale, or unverifiable required result is not success. A local run does not replace required remote checks. Recheck after any change to the title, head, or base that invalidates verification.

## Merge and confirm

Use GitHub squash merge with the checked PR title as the exact squash commit subject (`README.md`, “Commit conventions”). For an ordinary squash merge, use `gh pr merge` with the explicit PR, `--squash`, `--match-head-commit` set to the verified SHA, and `--subject` set to the checked title. Preserve applicable breaking-change notes in the squash body. If a required merge queue applies, use it only if its settings preserve the required squash method and title; let it verify the queued revision and wait for the actual merge. Never bypass protections, use administrator override, or push directly to `main`.

Confirm GitHub reports the PR merged into `main`, verify the resulting squash commit subject, and fetch `origin` to confirm that commit is reachable from `origin/main`. Do not reset or switch a dirty checkout to synchronize it. Post-merge image publishing and Android APK packaging are separate workflows; do not dispatch them. A pushed branch, open PR, or queued entry is not a completed merge. If blocked, state that the change has not merged and explain why; if GitHub reports a merge but a follow-up verification fails, report the merge and what could not be verified.
