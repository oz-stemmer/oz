# Releasing Öz

One workflow, `.github/workflows/release.yml`, builds every package, checks it, and then uploads
it to crates.io, PyPI, npm and a GitHub release. Nothing is uploaded until you approve it.

| Where | Package names |
|---|---|
| crates.io | `oz-dict`, `oz-core`, `oz-cli`, `oz-tantivy` |
| PyPI | `oz-stemmer` |
| npm | `oz-stemmer`, `oz-stemmer-wasm`, and one package per platform: `oz-stemmer-linux-x64-gnu`, `oz-stemmer-linux-arm64-gnu`, `oz-stemmer-darwin-x64`, `oz-stemmer-darwin-arm64`, `oz-stemmer-win32-x64-msvc`, `oz-stemmer-win32-arm64-msvc` |
| GitHub release | the `oz` command for six platforms, with a `SHA256SUMS` file |

An upload cannot be taken back. crates.io, PyPI and npm never accept the same version number
twice, even after it is deleted. If a version has a mistake, release the next one (0.1.1).

## One-time setup

Do these steps in this order. They take about half an hour. Do steps 3 and 5 on the day you
release: the npm token works for 7 days and the crates.io token for 30.

### 1. GitHub: the `release` environment

1. Open the repository's **Settings**, then **Environments**, then **New environment**. Name it
   `release` and choose **Configure environment**.
2. Tick **Required reviewers**, add yourself and choose **Save protection rules**. Leave
   **Prevent self-review** off, because you approve your own releases.
3. Under **Deployment branches and tags**, choose **Selected branches and tags**, then
   **Add deployment branch or tag rule**. Choose **Tag**, enter `v*` and choose **Add rule**.
   The secrets below are then only given to runs that start from a version tag.

The workflow stops before any upload if this environment is missing or has no required reviewer.

### 2. GitHub: protect the tags and turn on private reports

1. Open **Settings**, then **Rules**, then **Rulesets**, then **New ruleset** and
   **New tag ruleset**. Name it `release tags`, set **Enforcement status** to **Active**, and
   under **Target tags** add `v*`. Tick **Restrict creations**, **Restrict updates** and
   **Restrict deletions**, add yourself under **Bypass list**, and choose **Create**. Only you
   can then create or move a version tag.
2. Open **Settings**, then **Advanced Security** (under **Security** on some pages). Next to
   **Private vulnerability reporting**, choose **Enable**. `SECURITY.md` tells people to use it.

### 3. crates.io

1. Sign in at <https://crates.io> with your GitHub account.
2. In **Account Settings**, add your email address and open the link crates.io sends. crates.io
   does not accept uploads without a verified address.
3. In **API Tokens**, choose **New Token**. Name: `oz release`. Expiration: 30 days. Scopes:
   `publish-new` and `publish-update`. Crates: `oz-*`.
4. Copy the token. In GitHub, open **Settings**, **Environments**, `release`, and under
   **Environment secrets** add it with the name `CARGO_REGISTRY_TOKEN`.

### 4. PyPI (no token)

PyPI trusts the workflow itself, so there is no token to store.

1. Create an account at <https://pypi.org>, open the link PyPI sends to verify your email
   address, and turn on two-factor authentication.
2. Open **Your account**, then **Publishing**, and fill in **Add a new pending publisher** for
   GitHub:
   - PyPI project name: `oz-stemmer`
   - Owner: `oz-stemmer`
   - Repository name: `oz`
   - Workflow name: `release.yml`
   - Environment name: `release`

A pending publisher does not reserve the name. The name is yours after the first upload.

### 5. npm

1. Create an account at <https://www.npmjs.com>, open the link npm sends to verify your email
   address, and turn on two-factor authentication.
2. Open **Access Tokens**, then **Generate New Token**. Name: `oz release`. Expiration: 7 days.
   Tick **Bypass two-factor authentication**. Under **Packages and scopes**, set
   **Permissions** to **Read and write** (the choice that can publish, not only stage) and
   **Select packages** to **All packages**, because the packages do not exist yet. Choose
   **Generate Token** and copy it.
3. Add the token to the `release` environment as the secret `NPM_TOKEN`.

npm plans to stop uploads with such tokens on 28 February 2027. Release 0.1.0 before then, or
see [npm after February 2027](#npm-after-february-2027).

## Make a release

1. Merge the release pull request.
2. Optional: open **Actions**, then **Release**, then **Run workflow** on `main`, and leave
   **Dry run** ticked. It builds and checks everything, uploads nothing, and warns if step 1 of
   the setup is missing. Wait until it is green.
3. Create and push the tag from an up-to-date `main`:

   ```bash
   git checkout main && git pull
   git tag v0.1.0
   git push origin v0.1.0
   ```

4. Open the new run under **Actions**. After the builds pass, it shows
   **Review deployments**. Tick `release` and choose **Approve and deploy**. One approval starts
   all four uploads.
5. Check the results: <https://crates.io/crates/oz-core>, <https://pypi.org/project/oz-stemmer/>,
   <https://www.npmjs.com/package/oz-stemmer> and the **Releases** page of the repository.
6. Delete the npm token on npmjs.com and the `NPM_TOKEN` secret. The next npm release uses
   trusted publishing instead (see below).

If the run fails before you approve it, nothing was uploaded. Fix `main`, delete the tag
(`git push --delete origin v0.1.0`, then `git tag -d v0.1.0`) and tag again.

If an upload fails after you approve it, fix the cause (for example a missing secret) and choose
**Re-run failed jobs**. It asks for your approval again. Packages that are already uploaded are
skipped.

## Next releases

1. Change the version everywhere. `python3 scripts/release/check_versions.py` lists every place
   that does not match: `Cargo.toml` (three places: `[workspace.package]`, and the `oz-core` and
   `oz-dict` lines in `[workspace.dependencies]`), `bindings/node/Cargo.toml`,
   `bindings/python/Cargo.toml`, `bindings/node/package.json`, `bindings/node/package-lock.json`
   and `bindings/node/index.js` (rebuilt by `npm run build`). Then run `cargo update --workspace`
   in the repository root, in `bindings/node` and in `bindings/python`.
2. If a dependency changed, run `python3 scripts/release/third_party_notices.py`. It rewrites
   `docs/THIRD-PARTY-NOTICES.txt`, which every ready-built package carries.
3. Add a section for the version to `CHANGELOG.md`. It becomes the text of the GitHub release.
4. Merge, then tag as above.

crates.io tokens expire, so make a new one for each release. After the first release it only
needs the `publish-update` scope.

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

The workflow needs no change. After the first upload this way, open **Settings** then
**Publishing access** for each package on npmjs.com and choose
**Require two-factor authentication and disallow tokens**.

If the packages are not on npm yet and tokens no longer work, upload them by hand once. Run the
workflow by hand from the tag (**Use workflow from**: the tag) with **Dry run** ticked, download
its `npm-packages` file from the run page and unpack it. Then run
`npm publish <file>.tgz --access public` for each platform package first, `oz-stemmer-wasm`, and
`oz-stemmer` last. npm asks for your two-factor code. Then set up trusted publishing as above.
