# Contributing

Thanks for helping build Eldarin. This page is the short version. Each link has the detail.

## Set up

You need [Rust](https://rustup.rs), [uv](https://docs.astral.sh/uv/), which runs the checks'
tools, and Git. Agents also follow [AGENTS.md](AGENTS.md), setting up the repo on GitHub is
[docs/contributing/github-setup.md](docs/contributing/github-setup.md), and making a release is
[docs/contributing/releasing.md](docs/contributing/releasing.md).

```sh
cargo test                                       # the test suite
uv run --project scripts pre-commit install      # git hooks: formatting, messages, tests
```

## The rules

The principles behind them, for code and docs alike, are in
[docs/contributing/principles.md](docs/contributing/principles.md). Where no rule covers a case,
do what they would decide.

- **This repo is only the base.** Whatever can be written in the language is a layer, and belongs in
  another repo ([docs/design.md](docs/design.md#requirements)). The examples are short, and each
  shows one thing the base does.
- **Tests come first.** Write the failing test, make it pass, then tidy up. The core's
  [promises](docs/spec.md#promises) are what everything above relies on, so their tests are the
  product. Where tests go and how one reads:
  [docs/contributing/testing.md](docs/contributing/testing.md).
- **Branches, commits and PRs follow one convention**, and the hooks check it:
  `feat/short-name` branches and `feat(scope): description` commits
  ([docs/contributing/git.md](docs/contributing/git.md)).
- **Many small files over a few large ones.** A file holds only what changes together. An addition
  that would change for another reason than what's there goes in a new file
  ([single responsibility](docs/contributing/principles.md#solid-and-dry)).
- **The modules point down**: each uses only those below it
  ([docs/architecture.md](docs/architecture.md)).
- **Doc comments point down too**: each says what its own code promises, never which code uses it
  ([docs/contributing/comments.md](docs/contributing/comments.md)).
- **No unsafe code**, which the compiler enforces, and no dependency without a reason the pull
  request gives: whoever runs untrusted code trusts all of the seed.
- **clippy is strict** and rustfmt formats. Both run in the hooks and in CI. An `allow` gives its
  reason.
- **A value from a closed set is held as its type**, an enum, never a string or a number, so the
  compiler finds the case a `match` forgot.
- **Docs change with the code.** If a change alters something `docs/` describes, the same PR
  updates it.

## Checks, all in one place

The checks are defined once, in [.pre-commit-config.yaml](.pre-commit-config.yaml). Locally they run
as git hooks, and [CI](.github/workflows/ci.yml) runs the same file. To run them all by hand:

```sh
# formatting, the lockfile
uv run --project scripts pre-commit run --all-files
# clippy and the tests
uv run --project scripts pre-commit run --all-files --hook-stage pre-push
```

The checks' tools are Python ones, so they and their versions are kept in [scripts](scripts), apart
from Eldarin itself. `uv run` installs them the first time.

Two checks run elsewhere. CI also compiles the code for Windows and macOS, and a release runs
`cargo test` on every system it ships for, and tries each package it built
([package.sh](scripts/package.sh)).
