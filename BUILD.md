# Building Tsuki Sheets

## Building against the vendored egui fork

The UI builds against `storytold/egui` at a pinned revision, and that fork is not upstream: its
types carry fields upstream does not (`TextWrapping::max_rows`, for one). So:

- A struct literal against a fork type takes `..Default::default()`, never a list of named fields.
  A fork bump that adds a field then cannot break the build, and a literal that names every field
  breaks at the next bump for no reason.
- Read the field list from the fork's own source at the pinned revision before writing a literal.
  `git rev-parse` the pin in `Cargo.toml`, then fetch the file from that revision; do not write a
  literal against the signature you remember from upstream.

## Check before you push

`cargo check --workspace --all-targets` locally, before every push. It is a type check without
codegen, it is incremental after the first run, and it catches in seconds what the gate would
otherwise report 13-20 minutes later, after a dispatched run has already been wasted. Clippy is
for lints; type errors are the author's to catch.

`rustfmt --edition 2024 <files>` still runs before every push.
