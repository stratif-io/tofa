# Tofa — Claude Code Guidelines

## Files not to commit

`docs/superpowers/` contains AI planning specs and must never be committed — it is gitignored.

## Commit messages

All commits must follow **Conventional Commits** (`https://www.conventionalcommits.org`):

```
<type>(<optional scope>): <description>

[optional body]

[optional footer]
```

Allowed types: `feat`, `fix`, `docs`, `style`, `refactor`, `test`, `chore`, `ci`, `perf`, `build`.

Examples:
- `feat(cli): add scan command for QR codes`
- `fix(core): handle missing id field in VaultEntry`
- `ci: split macOS and Linux jobs`
- `docs: update README with import formats`

Never use free-form commit messages like `"update stuff"` or `"wip"`.

## Branch names

All branches must follow the pattern `<type>/<short-description>`:

```
feat/qr-import
fix/list-display-name
ci/release-please-config
docs/readme-rewrite
refactor/remove-drag-drop
```

Types mirror the commit types above. Words separated by hyphens, all lowercase.

## Workflow

All feature work is done in **git worktrees** managed by the `superpowers:using-git-worktrees` skill. Never work directly on `main`. Each task gets its own worktree + branch, following the branch naming convention above.

## Releases

**Merging into `main` ships**: there is no other branch, and no manual step. `release.yml` checks `main`, lets release-please version what changed, merges its pull request by itself, then builds and publishes. [`CONTRIBUTING.md`](./CONTRIBUTING.md) says how to hold a release and how to complete one that failed.

release-please manages **`tofa`**, **`tofa-core`**, and **`tofa-macos`** (`tofa-app/src-tauri`). Each is an independent package — no `linked-versions` grouping (that caused empty release PR loops). Its `cargo-workspace` plugin updates the `tofa-core` dependency of the other two, and releases them with it.

- `tofa` tags as `vX.Y.Z` (no component prefix) — `install.sh` looks for it. Its `package-name` is empty for that reason: with any other one, release-please merges a release of `tofa` alone, then tags nothing
- `tofa-core` tags as `tofa-core-vX.Y.Z`
- `tofa-macos` tags as `tofa-macos-vX.Y.Z` — its release must stay the "latest" of GitHub: the installed apps look for their updates there
