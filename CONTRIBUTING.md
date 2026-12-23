# Contributing

This repo holds to the same bar as [localnetwork](https://github.com/cutenode/localnetwork/blob/main/.github/CONTRIBUTING.md). CI checks all of it, and the "CI passed" check has to pass before anything merges.

## The bar

- **Tests cover every line you change.** CI fails a pull request if any line it adds or changes isn't run by a test (patch coverage, 100%). The whole crate also has to stay above the thresholds in [.cargo/config.toml](.cargo/config.toml). Raise them to just under the new numbers when coverage goes up.
- **Hegel property tests for each path you add.** Property tests use [hegel](https://crates.io/crates/hegeltest) and are named `prop_*`. They're held to the same thresholds on their own, so they have to reach what the rest of the suite does.
- **The iTunesDB parser has a fuzz target.** It reads whatever an iPod holds, so it gets fuzzed weekly. Targets live in `fuzz/` (`cargo fuzz init`), with seeds in `fuzz/seeds/<target>/`.
- **Fixtures are built by the tests, or scrubbed.** Never commit a real iTunesDB or any part of one. It's someone's library. Build databases byte by byte in the tests, or trim a real one down to made-up titles, names and paths before it goes anywhere near git.
- **No FairPlay or Audible decoding.** Protected files (`.m4p` from the iTunes Store, Audible's `.aa` and `.aax`) get left out with a warning. Never decrypt them.
- **Facts only from other iPod projects.** The iTunesDB layout is public knowledge, but libgpod's code is LGPL. Use what the format is, not anyone's code.
- **Conventional Commits.** Every commit message is `type(scope): summary` ([committed.toml](committed.toml)).
- **American English** in code, comments and docs. typos checks it.

## Layout

The crate lives at the root: `Cargo.toml`, `src/`, `locallibrary-plugin.json`, and `fuzz/` with its own `Cargo.toml` and `Cargo.lock`.

- It builds a program (a `[[bin]]` target) that serves the plugin protocol over stdin and stdout. That's what a release ships and what `plugin install` runs. Test it by running it, so it counts toward coverage.
- `loclib-plugin` comes from localnetwork by git until it's on crates.io.
- Tests go in files of their own (`tests.rs`), which coverage leaves out.
- `rust-version` is set, and the manifest's `version` matches the crate's.

## Setup

```sh
rustup toolchain install    # the toolchain rust-toolchain.toml pins
rustup target add x86_64-pc-windows-gnu
cargo install --locked cargo-nextest cargo-llvm-cov cargo-shear cargo-deny cargo-fuzz
brew install lefthook typos-cli taplo committed node
lefthook install            # pre-commit, pre-push and commit-msg hooks
```

## Checks

What CI runs, and how to run it here:

| Check | Command |
| --- | --- |
| Format | `cargo fmt --all --check && cargo fmt --manifest-path fuzz/Cargo.toml --check` |
| Unused dependencies | `cargo shear` |
| Clippy | `cargo clippy --all-targets --locked -- -D warnings` |
| Clippy, fuzz targets | `cargo clippy --manifest-path fuzz/Cargo.toml --all-targets --locked -- -D warnings` |
| Clippy for Windows | `cargo clippy --all-targets --locked --target x86_64-pc-windows-gnu -- -D warnings` |
| Doctests and docs | `cargo test --doc --locked && cargo doc-strict` |
| Tests | `cargo nextest run --locked` |
| Coverage | `cargo coverage` (add `--open` for the HTML report) |
| Hegel coverage | `cargo hegel-coverage` |
| Patch coverage | see below |
| Oldest Rust | `cargo +1.97 check --lib --bins --locked`, with the crate's `rust-version` |
| Dependencies | `cargo deny --locked check advisories bans licenses sources` |
| Spelling | `typos` |
| TOML format | `taplo fmt --check` |
| Workflows | `actionlint && zizmor --offline --config .github/zizmor.yml .github` |
| Commit messages | `committed origin/main..HEAD` |

Patch coverage uses localnetwork's [tools/coverage](https://github.com/cutenode/localnetwork/tree/main/tools/coverage), so both repos count lines the same way. With a localnetwork checkout beside this one:

```sh
cargo coverage --no-report
cargo coverage-report --lcov --output-path target/lcov.info
node ../localnetwork/tools/coverage/cli.ts patch target/lcov.info
```

macOS and Windows run the tests in the merge queue. Add the `all-os` label to a pull request to run them sooner (from its next push).

### Fuzzing

Fuzzing needs nightly:

```sh
cargo +nightly fuzz run TARGET fuzz/corpus/TARGET fuzz/seeds/TARGET -- -create_missing_dirs=1
```

## Weekly runs

[scheduled.yml](.github/workflows/scheduled.yml) runs every Monday, and from Actions > Scheduled > Run workflow:

- each fuzz target for ten minutes
- the Hegel properties for twenty, on fresh inputs
- a release build for every target
- new RustSec advisories, external links and zizmor's online audits
- the plugin against localnetwork's `main`: its tests against main's `loclib-plugin`, then `locallibrary plugin try` from main on the program and manifest

That last one is how a protocol change shows up before a locallibrary release breaks the plugin. A failed weekly run opens an issue labeled `scheduled-failure`.

## Releasing

1. In a pull request, bump `version` in `Cargo.toml` and `locallibrary-plugin.json` to the same version.
2. Once it merges, tag main: `git tag vX.Y.Z && git push origin vX.Y.Z`.
3. [release.yml](.github/workflows/release.yml) checks the tag against both versions and runs `locallibrary plugin try` against the localnetwork commit `Cargo.lock` pins. Then it builds the program for each computer locallibrary runs on (macOS arm64, Linux x86-64, Windows x86-64; at most 16 MiB each) and publishes a GitHub Release with them, the manifest and `SHA256SUMS`.
4. Publish the `software.release` records `plugin install` reads from your Atmosphere account, with the manifest and one blob per program ([how a release looks](https://github.com/cutenode/localnetwork/blob/main/apps/locallibrary/docs/plugins.md#installing-one)). There's no tool for this step yet. Put the `at://` link in the release notes.

The manifest's artifact in those records has the type locallibrary reads plugins by, `computer.localnetwork.locallibrary.plugin` today. localnetwork is renaming it to `dev.prty.locallibrary.plugin` (LOC-1707), so the first release's records go out after that lands, under the new name. Until then a GitHub Release is all there is, and the README's "Run it now" uses it.
