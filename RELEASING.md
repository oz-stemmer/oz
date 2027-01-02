# Releasing Öz

One workflow, `.github/workflows/release.yml`, builds every package, checks it, and then uploads
it to crates.io, PyPI, npm and a GitHub release. Nothing is uploaded until you approve it.

| Where | Package names |
|---|---|
| crates.io | `oz-dict`, `oz-core`, `oz-cli`, `oz-tantivy` |
| PyPI | `oz-stemmer` |
| npm | `oz-stemmer`, `oz-stemmer-wasm`, and one package per platform: `oz-stemmer-linux-x64-gnu`, `oz-stemmer-linux-arm64-gnu`, `oz-stemmer-darwin-x64`, `oz-stemmer-darwin-arm64`, `oz-stemmer-win32-x64-msvc`, `oz-stemmer-win32-arm64-msvc` |
| GitHub release | the `oz` command for six platforms, with a `SHA256SUMS` file |

## One-time setup

Do these steps once, in this order. They take about half an hour.

### 1. GitHub: the `release` environment

1. Open the repository's **Settings**, then **Environments**, then **New environment**. Name it
   `release`.
2. Tick **Required reviewers** and add yourself. Leave **Prevent self-review** off, because you
   approve your own releases.
3. Under **Deployment branches and tags**, choose **Selected branches and tags**, then
   **Add deployment branch or tag rule**, choose **Tag**, and enter `v*`. The secrets below are
   then only given to runs that start from a version tag.

The workflow stops before any upload if this environment is missing or has no required reviewer.

### 2. GitHub: private security reports

Open **Settings**, then **Advanced Security** (called **Security** on some accounts), and enable
**Private vulnerability reporting**. `SECURITY.md` tells people to use it.

### 3. crates.io

1. Sign in at <https://crates.io> with your GitHub account.
2. In **Account Settings**, add and verify your email address. crates.io does not accept uploads
   without it.
3. In **API Tokens**, choose **New Token**. Name: `oz release`. Expiration: 30 days. Scopes:
   `publish-new` and `publish-update`. Crates: `oz-*`.
4. Copy the token. In GitHub, open **Settings**, **Environments**, `release`, and under
   **Environment secrets** add it with the name `CARGO_REGISTRY_TOKEN`.

### 4. PyPI (no token)

PyPI trusts the workflow itself, so there is no token to store.

1. Create an account at <https://pypi.org> and turn on two-factor authentication.
2. Open **Your account**, then **Publishing**, and fill in **Add a new pending publisher** for
   GitHub:
   - PyPI project name: `oz-stemmer`
   - Owner: `oz-stemmer`
   - Repository name: `oz`
   - Workflow name: `release.yml`
   - Environment name: `release`

A pending publisher does not reserve the name. The name is yours after the first upload.

### 5. npm

1. Create an account at <https://www.npmjs.com> and turn on two-factor authentication.
2. Open **Access Tokens**, then **Generate New Token**. Name: `oz release`. Expiration: 7 days.
   Tick **Bypass two-factor authentication**. Under **Packages and scopes**, choose
   **Read and write** for **All packages** (the packages do not exist yet).
3. Add the token to the `release` environment as the secret `NPM_TOKEN`.

npm plans to stop uploads with such tokens on 28 February 2027. Release 0.1.0 before then, or
see [npm after February 2027](#npm-after-february-2027).

## Make a release

1. Optional: open **Actions**, then **Release**, then **Run workflow** on `main`, and leave
   **Dry run** ticked. It builds and checks everything and uploads nothing. Wait until it is green.
2. Create and push the tag from an up-to-date `main`:

   ```bash
   git checkout main && git pull
   git tag v0.1.0
   git push origin v0.1.0
   ```

3. Open the new run under **Actions**. After the builds pass, it shows
   **Review deployments**. Tick `release` and choose **Approve and deploy**. One approval starts
   all four uploads.
4. Check the results: <https://crates.io/crates/oz-core>, <https://pypi.org/project/oz-stemmer/>,
   <https://www.npmjs.com/package/oz-stemmer> and the **Releases** page of the repository.
5. Delete the npm token on npmjs.com and the `NPM_TOKEN` secret if you do not need them again.

If an upload fails, fix the cause (for example a missing secret) and choose
**Re-run failed jobs**. Packages that are already uploaded are skipped.

## Next releases

1. Change the version everywhere. `python3 scripts/release/check_versions.py` lists every place
   that does not match: `Cargo.toml` (two places), `bindings/node/Cargo.toml`,
   `bindings/python/Cargo.toml`, `bindings/node/package.json` and `package-lock.json`. Then run
   `cargo update --workspace` in the repository root, `bindings/node` and `bindings/python`.
2. Add a section for the version to `CHANGELOG.md`. It becomes the text of the GitHub release.
3. Merge, then tag as above.

crates.io tokens expire, so make a new one for each release.

### npm after February 2027

Before the second npm release, switch npm to trusted publishing, which needs no token. It only
works for packages that already exist, and a new setting expires if no upload uses it within
2 days, so do it just before the release. With npm 11.15 or newer:

```bash
for p in oz-stemmer oz-stemmer-wasm oz-stemmer-linux-x64-gnu oz-stemmer-linux-arm64-gnu \
         oz-stemmer-darwin-x64 oz-stemmer-darwin-arm64 oz-stemmer-win32-x64-msvc \
         oz-stemmer-win32-arm64-msvc; do
  npm trust github "$p" --repo oz-stemmer/oz --file release.yml --env release --allow-publish --yes
done
```

Then delete the `NPM_TOKEN` secret. The workflow needs no change.

If the packages are not on npm yet and tokens no longer work, upload them by hand once: run the
dry run, download its `npm-packages` file from the run page, unpack it, and run
`npm publish <file>.tgz --access public` for each platform package first and `oz-stemmer` last.
npm asks for your two-factor code. Then set up trusted publishing as above.
