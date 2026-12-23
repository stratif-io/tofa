# Contributing to TOFA

Thanks for your interest in TOFA. This file is short on purpose: the
[docs site](https://docs.tofa.stratif.io/) says how everything works.

## Reporting a bug

[Open an issue](https://github.com/stratif-io/tofa/issues/new/choose). For
security issues, see [SECURITY.md](./SECURITY.md) instead.

## Requesting a vendor migration

Want TOFA to import from an authenticator we don't yet support?
[Open an issue](https://github.com/stratif-io/tofa/issues/new/choose) that shows
the export format, with a sample file if you can make one **without real
secrets**. The current matrix is in the README.

## Pull requests

- Branch from `main` using the pattern `<type>/<short-description>` (e.g.
  `feat/import-1password`, `fix/list-truncation`, `docs/recipe-aegis`).
- Commits must follow [Conventional Commits](https://www.conventionalcommits.org).
  They write the changelog and choose the next version. Allowed types: `feat`,
  `fix`, `docs`, `style`, `refactor`, `test`, `chore`, `ci`, `perf`, `build`.
- Add tests for new behavior.
- One logical change per PR. Bundle related fixes; split unrelated ones.

What CI checks can be run at home:

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -p xtask -- gen-docs      # after a change to a command or to an option
```

A new page of the [docs](./docs/book/src) starts with two comments, its `title` and
its `description`: search engines show them, and CI refuses a page without them.

And for the app, on a Mac:

```bash
cargo clippy -p tofa-app --all-targets -- -D warnings
cargo test -p tofa-app
cd tofa-app && npm ci && npx playwright-core install webkit && npm test
```

## From `main` to the users

**Merging into `main` ships.** There is no other branch, and nothing to do by
hand. The [release workflow](./.github/workflows/release.yml):

1. checks `main` again;
2. gives a new version to each package that a `feat`, a `fix` or a `perf` has
   changed, in a pull request that it merges by itself;
3. builds, then publishes to GitHub, crates.io and Homebrew;
4. installs what it has published, and tries it.

A change to the [site](./landing) or to the [docs](./docs/book) goes online by
itself too, without any release.

For the maintainers:

- **A release failed half-way?** It is still a draft that nobody sees. Once the
  cause is gone, *Actions → Release → Run workflow* completes the same version.
- **Squash, or merge commit?** Squash by default: the title becomes the line of
  the changelog. A merge commit suits a pull request whose commits each deserve
  theirs. Its title is read too, for every package that the pull request touches:
  give it a type that releases nothing, such as `chore`.
- **Not now?** Set the repository variable `HOLD_RELEASES` to `true`: changes
  gather in the release pull request until you merge it.
- **A dependency has to be updated at once?** On its own, a change to
  `Cargo.lock` waits for the next release. Raise the version in the `Cargo.toml`
  of the package as well, in a `fix` commit.

## Discussions

For open-ended questions, design ideas, or "is anyone using TOFA for X?",
open a [discussion](https://github.com/stratif-io/tofa/discussions) instead
of an issue.

## License

By contributing, you agree your work is released under the same MIT license
as the rest of the project.
