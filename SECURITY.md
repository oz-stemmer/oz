# Security policy

## Supported versions

Security fixes go to the newest release (0.1.x today) and to the `main` branch. This covers every
package made from this repository: the crates, the `oz` command, the Python package and the
Node.js and WebAssembly packages.

## What counts as a security problem

Öz is often used on text from unknown sources, such as search queries. These count as security
problems:

- input that makes the stemmer or the `oz` command crash (panic);
- input that makes it run forever, or far slower than usual;
- input that makes it use far more memory than the size of the input.

A wrong stem is not a security problem. Please report it as a normal issue.

## How to report

Please do not report a security problem in a public issue.

Open the **Security** tab of this repository (newer pages call it **Security and quality**) and
choose **Report a vulnerability**. This sends a
private report to the maintainers. If you do not see that button, open an issue that only asks for
a private way to reach the maintainers, without any detail of the problem. Include in the report:

- the input that causes the problem (attach it as a file if it has unusual characters);
- the version or commit, and how you ran Öz (Rust library, `oz` command, or a binding);
- what happened and what you expected.

We will confirm that we received the report, agree a fix with you, and credit you in the release
notes unless you prefer not to be named.

## Checking a download

Every release is built by the `Release` workflow in this repository, from the tagged commit:

- the `oz` archives on the release page come with a `SHA256SUMS` file and a signed statement of
  where they were built, which `gh attestation verify <file> --repo oz-stemmer/oz` checks;
- the npm packages carry a provenance statement, shown on their npm page;
- the PyPI files carry PyPI's own statement that they came from this workflow.
