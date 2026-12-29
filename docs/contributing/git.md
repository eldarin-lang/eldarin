# Branches, commits and merging

There are three rules, and a hook checks each one so you don't have to remember them:

1. **Work on a short-lived branch** named `<type>/<short-description>`.
2. **Write each commit message as a [Conventional Commit](https://www.conventionalcommits.org/en/v1.0.0/)**: `<type>(<scope>): <description>`.
3. **Land on `main` through a pull request** whose checks pass. It's squash-merged, so its title
   becomes the commit on `main`. A ruleset enforces this on GitHub
   ([github-setup.md](github-setup.md)).

The types, what each is for, and which branches are allowed are defined in one place,
[`scripts/conventions.py`](../../scripts/conventions.py). The hooks and CI both run that script.

## Set up once

```sh
uv run --project scripts pre-commit install    # the commit, commit-msg and pre-push hooks
```

Every hook runs a tool that `rust-toolchain.toml` or `scripts/uv.lock` pins, so the hooks and CI
always use the same versions. To run every hook by hand, see
[CONTRIBUTING.md](../../CONTRIBUTING.md#checks-all-in-one-place).

## Branches

- `main` is always releasable, and nobody pushes to it directly.
- A working branch is `<type>/<short-description>`, in lowercase words joined by hyphens:
  `feat/integers`, `fix/paused-run-fuel`, `docs/known-limits`. One more `/` is allowed to
  group work, as in `feat/text/parse`.
- `release/<version>` branches are allowed for a release that needs one.
- Dependabot's branches, `dependabot/...`, are exempt, as its pull requests are
  ([below](#pull-requests)).
- Keep a branch to one change, and keep it short-lived. Bring it up to date with `main` by
  rebasing or with GitHub's *Update branch* button: it's squashed either way.

## Commit messages

```
fix(reader): say which line a missing bracket is on

The message said only that one was missing, so finding it in a long file took a search. It now
names the line of the bracket that was never closed.

Refs: #42
```

- **The header** is `<type>(<scope>): <description>`, at most 72 characters, with no period at
  the end. Write the description in the imperative ("add", not "added").
- **The scope** is optional: the part of the code the commit touches, in lowercase words joined
  by hyphens. Scopes are the seed's modules, plus `deps` and `docs`. The checker doesn't hold a
  fixed list, so a new part needs no change to it.
- **Breaking changes** get a `!` before the colon (`feat(machine)!: …`) and a `BREAKING CHANGE:`
  footer that says what to do about them. A breaking change is one
  that makes a program do something else, by what [spec.md](../spec.md) says, or that changes a
  command-line option.
- **The body** says why. The diff already says what.
- **Keep a branch's commits tidy**: one logical change each, with the tests that cover it. Their
  messages become the body of the commit on `main`, which is why CI checks them too.
- `fixup!` and `squash!` commits are fine while you work, and CI refuses them in a pull request,
  since their messages would land in that body, so squash them first:
  `git rebase -i --autosquash main`.

## Pull requests

- **Pull requests are squash-merged.** The title, a Conventional Commit header, becomes the
  commit's header on `main`, and the branch's commit messages become its body.
- **One pull request is one logical change**, since it lands as one commit, and it passes the
  checks as a whole.
- CI ([ci.yml](../../.github/workflows/ci.yml)) runs every hook on Linux, compiles the code for the
  other systems, and checks the branch name, the PR title and every commit message. Its `ci` job
  passes only when all of them do, and it's the check `main` requires:
  [github-setup.md](github-setup.md) sets that up. `cargo test` runs on the other systems when
  a [release](releasing.md) is made.
- **A pull request Dependabot opens skips those three checks**, known by its author, which no one
  else can be, never by its branch's name; every hook still runs.
- [The PR template](../../.github/pull_request_template.md) holds the short checklist.

### Merging

Once `ci` passes, choose **Squash and merge**, and keep the title GitHub offers: it's the pull
request's title, which CI has checked. A pull request Dependabot opens is the exception: change its
title to the [commit message form](#commit-messages) first, such as
`build(deps): bump ruff to 0.18`. Read what it changes before merging: this repo merges nothing
Dependabot opens by itself, so whatever builds a release has had a person's review.

## Changing the conventions

Edit `TYPES` or the patterns in `scripts/conventions.py`, its tests in
`scripts/test_conventions.py`, and this page. The hooks and CI pick up the change from the
script itself.
