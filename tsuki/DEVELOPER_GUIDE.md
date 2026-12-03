# Tsuki Sheets developer guide

Tsuki Sheets is a fork of GridCraft (https://github.com/storytold/gridcraft), MIT OR Apache-2.0. Licences and attribution stay in the repo (LICENSE-*, NOTICE, ATTRIBUTION.md). Baseline: upstream a4d025e7 (0.20.0). See tsuki/UPSTREAM.md.

## Build
Local builds are slow; the project is built in GitHub Actions.
- `tsuki-build.yml`: Windows x64 exe.
- `tsuki-package.yml`: MSI and portable zip for x64 and ARM64 (unsigned unless signing secrets are set). Input `ref` selects the branch to build; it defaults to main.
- `tsuki-fixtures.yml`: runs the KNUFFIXX fixtures through gridcraft-cli.
- `tsuki-bench.yml`: `cargo xtask bench`.
- `tsuki-regen.yml`: regenerates the keytips file and uploads a patch.
Do not run upstream release.yml or nightly workflows on the fork without the owner's OK.

## Before pushing
Run `cargo fmt --all -- --check`. User-visible strings: the product name is "Tsuki Sheets"; internal crate and binary names are still gridcraft-* to keep upstream merges easy. Golden files containing the default author string and the generated keytips file must be regenerated after renames (use tsuki-regen).

## Syncing with upstream
1. `git fetch https://github.com/storytold/gridcraft.git main`
2. Merge on a branch, not on main. Expect conflicts in files touched by the rebrand (user-visible strings, packaging/windows/*).
3. Run the gate (CI), fixtures and package workflows on the branch before merging.
4. Single upstream fixes can be cherry-picked from a PR: `git fetch <upstream> pull/N/head`, keeping authorship (done for #3458).

## Verification rule
Claims go into USER_FEEDBACK.md and FEATURE_PARITY_MATRIX.md only with evidence (run ID, file, test). Nothing has been run on a real Windows machine yet.
