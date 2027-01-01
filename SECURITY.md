# Security policy

## Supported versions

Öz has no release yet. Security fixes go to the `main` branch. After the first release, fixes go to
the newest release.

## What counts as a security problem

Öz is often used on text from unknown sources, such as search queries. These count as security
problems:

- input that makes the stemmer or the `oz` command crash (panic);
- input that makes it run forever, or far slower than usual;
- input that makes it use far more memory than the size of the input.

A wrong stem is not a security problem. Please report it as a normal issue.

## How to report

Please do not report a security problem in a public issue.

Open the **Security** tab of this repository and choose **Report a vulnerability**. This sends a
private report to the maintainers. Include:

- the input that causes the problem (attach it as a file if it has unusual characters);
- the version or commit, and how you ran Öz (Rust library, `oz` command, or a binding);
- what happened and what you expected.

We will confirm that we received the report, agree a fix with you, and credit you in the release
notes unless you prefer not to be named.
