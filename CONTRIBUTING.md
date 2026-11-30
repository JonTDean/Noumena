# Contributing to Noumena

Thanks for helping. This page covers what every change needs.

Open issues and pull requests on [Gitea](https://git.obaven.org/jdean/Noumena).
Use the `gitea` remote for normal pushes and pull the latest Gitea `main` before
starting a branch. GitHub exports are explicit and never replace local review.

## Before you push

Run the same checks CI runs:

```sh
moon run root:setup   # once, installs the pinned tools
moon run :ci
```

`:ci` formats, lints, tests, checks the structural limits, checks dependency licences and advisories,
checks REUSE licensing, checks the simulation crates stay free of rendering crates, and runs the server
smoke test.

## Developer Certificate of Origin

Every commit must be signed off, which certifies the [DCO](https://developercertificate.org):

```sh
git commit -s
```

The `commit-msg` hook and CI reject commits without a `Signed-off-by:` line. There is no CLA.

One exemption: dependency updates opened by the configured Renovate bot. A sign-off certifies a person's
authorship, which a bot can't give, so CI skips commits authored by `renovate[bot]` in pull requests
opened by that bot, verified against the forge API. Every other commit, including any commit a person adds to a Renovate PR, must be
signed off. See `tools/dco-check.sh`.

## Commit messages

Use [Conventional Commits](https://www.conventionalcommits.org). Allowed types:
`feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `build`, `ci`, `chore`.
Subjects stay under 72 characters. Pull requests are squash-merged, so the PR title must follow the same
format; the changelog is generated from it.

## Structural limits

Every Rust source tree (`src/`, `tests/`, `benches/`, `examples/` of each package) must keep:

- 0–3 child directories that contain Rust source, per directory;
- 1–4 `.rs` files per directory;
- at most 200 source lines per file (blank and comment-only lines don't count).

`moon run root:governance` checks this. Split modules by responsibility, not at arbitrary line numbers.
Put tests in each package's `tests/` directory.

## Scope and the roadmap

Each version has an expectation doc in [`docs/versions/`](docs/versions). Changing what a version
delivers is done by a pull request to its doc. A release can't be tagged until its doc's exit checklist
is complete.

## Conduct and security

Follow the [Code of Conduct](CODE_OF_CONDUCT.md). Report vulnerabilities privately as described in
[SECURITY.md](SECURITY.md).
