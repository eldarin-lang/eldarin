# Setting up the repo on GitHub

What to configure on GitHub so that `main` changes only through a pull request whose checks
pass, as [git.md](git.md) says, and a release publishes only from a version tag a maintainer pushed
and approved, as [releasing.md](releasing.md) says. A repo admin does it once. Setting up a clone is
in [CONTRIBUTING.md](../../CONTRIBUTING.md#set-up).

The ruleset is a file, [`.github/rulesets/main.json`](../../.github/rulesets/main.json), so a
change to it is reviewed like code. GitHub doesn't read that file itself: after a change lands,
apply it with the command in [step 2](#2-protect-main).

## Before you start

- **Make the repo public, or have a paid plan.** On GitHub Free, rulesets and environments with
  reviewers work in public repos only, so a private repo on Free has the hooks and CI, and nothing
  on GitHub enforces them. The attestations a release makes need a public repo on any plan but
  Enterprise Cloud.
- **`gh`, signed in as an admin of the repo** (`gh auth login`). Run the commands from a clone:
  `gh` fills `{owner}/{repo}` in from its remote.

## 1. Allow only squash merging

A pull request lands as one commit, titled with the pull request's title and with the branch's
commit messages as its body, so rebase and merge commits are off. Updating a branch and
deleting it after the merge are on.

```sh
gh api -X PATCH 'repos/{owner}/{repo}' \
  -F allow_squash_merge=true -F allow_rebase_merge=false -F allow_merge_commit=false \
  -f squash_merge_commit_title=PR_TITLE -f squash_merge_commit_message=COMMIT_MESSAGES \
  -F allow_update_branch=true -F delete_branch_on_merge=true
```

In the browser it's **Settings → General → Pull Requests**.

## 2. Protect main

Create the ruleset from the file:

```sh
gh api -X POST 'repos/{owner}/{repo}/rulesets' --input .github/rulesets/main.json
```

To apply a change to the file later, replace the ruleset with it:

```sh
id=$(gh api 'repos/{owner}/{repo}/rulesets' --jq '.[] | select(.name == "main") | .id')
gh api -X PUT "repos/{owner}/{repo}/rulesets/$id" --input .github/rulesets/main.json
```

In the browser it's **Settings → Rules → Rulesets → New ruleset → Import a ruleset**.

| Rule | Why |
|---|---|
| Restrict deletions, block force pushes | `main`'s history never changes |
| Require linear history | No merge commits on `main` |
| Require a pull request, with no approvals and squash as the only merge method | Every change goes through CI. Approvals aren't required, and a pull request lands as one commit |
| Require the `ci` check, on a branch that's up to date | `ci` is the last job in [ci.yml](../../.github/workflows/ci.yml), and passes only when every other job did, so the ruleset never lists the matrix. Up to date means it holds the latest `main`, so what CI tested is what lands |

Nobody can bypass the ruleset. An admin who needs to change `main` another way changes the
ruleset, which is on the record.

## 3. Keep Actions read-only

In **Settings → Actions → General → Workflow permissions**, choose *Read repository contents
and packages permissions*. The workflow asks for `contents: read` itself, and this makes it the
default for any workflow that forgets to.

## 4. Turn on Dependabot's security updates

Dependabot alerts on a dependency with a known vulnerability, and opens a pull request that fixes
it. Its weekly version updates are set in [`.github/dependabot.yml`](../../.github/dependabot.yml),
which GitHub reads itself.

```sh
gh api -X PUT 'repos/{owner}/{repo}/vulnerability-alerts'
gh api -X PUT 'repos/{owner}/{repo}/automated-security-fixes'
```

In the browser it's the repo's security settings, under *Dependabot*.

## 5. Make the release environment

[release.yml](../../.github/workflows/release.yml) publishes from the environment `release`. It
deploys only from a `v*` tag, and waits for its reviewer's approval: these commands make whoever
runs them the reviewer, and more can be added in the settings. Self-review is allowed while one
maintainer approves their own release; turn on `prevent_self_review` once there are two.

```sh
me=$(gh api user --jq .id)
gh api -X PUT 'repos/{owner}/{repo}/environments/release' --input - <<EOF
{"prevent_self_review": false, "reviewers": [{"type": "User", "id": $me}],
 "deployment_branch_policy": {"protected_branches": false, "custom_branch_policies": true}}
EOF
gh api -X POST 'repos/{owner}/{repo}/environments/release/deployment-branch-policies' \
  -f name='v*' -f type=tag
```

In the browser it's **Settings → Environments**: *Required reviewers*, and *Deployment branches and
tags* set to the tag pattern `v*`.

Then make releases immutable, so a published release's files and tag can't be changed:

```sh
gh api -X PUT 'repos/{owner}/{repo}/immutable-releases'
```

## 6. Protect release tags

A version tag starts a release, so only organization owners may create, move or delete a `v*`
tag, as [`.github/rulesets/release-tags.json`](../../.github/rulesets/release-tags.json) says. It
covers every `v*` tag, more than the workflow's version patterns, so no tag that might start a
release is left open. Unlike `main`'s ruleset, owners bypass this one: that's how they release.

```sh
gh api -X POST 'repos/{owner}/{repo}/rulesets' --input .github/rulesets/release-tags.json
```

To apply a change to the file later, replace the ruleset with it:

```sh
id=$(gh api 'repos/{owner}/{repo}/rulesets' --jq '.[] | select(.name == "release-tags") | .id')
gh api -X PUT "repos/{owner}/{repo}/rulesets/$id" --input .github/rulesets/release-tags.json
```

## Merging a pull request

Once `ci` passes, choose **Squash and merge**, and keep the title GitHub offers: it's the pull
request's title, which CI has checked. A pull request Dependabot opens is the exception, as
[git.md](git.md#pull-requests) says: change its title to the commit message form first, such as
`build(deps): bump ruff to 0.18`. Read what it changes before merging: this repo merges nothing
Dependabot opens by itself, so whatever builds a release has had a person's review.
