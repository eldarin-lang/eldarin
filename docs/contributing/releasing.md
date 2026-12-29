# Releasing

How a version reaches GitHub's releases, as one package for each system, so nobody needs Rust to run
Eldarin. [release.yml](../../.github/workflows/release.yml) publishes it from its tag: on each
system it runs the tests, then builds and tries the package once, and it attaches those same files
once a maintainer approves. Each gets an attestation of the workflow that built it. The systems are
listed in [packages.yml](../../.github/workflows/packages.yml).

It needs the environment and the tag protection in [github-setup.md](github-setup.md), steps
[5](github-setup.md#5-make-the-release-environment) and
[6](github-setup.md#6-protect-release-tags).

## Make a release

1. **Choose the version**, in the form Cargo takes: `0.2.0`, or a pre-release such as
   `0.2.0-alpha.1`. Until 1.0, a [breaking change](git.md#commit-messages) raises the middle number.
2. **Set the version** in `Cargo.toml`, on a branch, run `cargo check` to bring `Cargo.lock` in
   step, and land it on `main` as `build: release <version>`.
3. **Tag that commit, as it landed on `main`, and push the tag**, once `ci` has passed on it. Only
   an organization owner can push a `v*` tag.

   ```sh
   git tag -a v<version> -m v<version>
   git push origin v<version>
   ```

4. **Approve it.** In the run on GitHub, choose **Review deployments** and approve `release`.

If the run fails before it publishes, delete the tag (`git push origin :v<version>`, then
`git tag -d v<version>`), fix the cause, and tag again. A published release is never changed: if
something is wrong with it, release the next version.

## Check a download

`SHA256SUMS` lists each package's hash. To check that a package was built by this repo's workflow:

```sh
gh attestation verify eldarin-<system>.tar.gz --repo eldarin-lang/eldarin
```

The programs aren't signed for Windows or macOS, so either may warn before it runs one.
