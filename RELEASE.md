# Release

## Preconditions

- `cargo fmt --all -- --check` passes.
- Host Clippy, tests, and docs pass.
- The full AVR Clippy matrix passes.
- `mkdocs build --strict` passes.
- Version is updated in `Cargo.toml` and `CHANGELOG.md`.

## Publish order

`uvi-hal`, `uvi-core`, and `uvi` depend on workspace crates, so publish leaves
first:

```sh
cargo publish -p uvi-build
cargo publish -p uvi-hal
cargo publish -p uvi-macros
cargo publish -p uvi-core
cargo publish -p uvi
```

Wait for the crates.io index to update between steps if Cargo cannot resolve the
previous crate. `cargo package -p uvi-build` can be verified before the first
publish; packages that depend on unpublished workspace crates must use
`--no-verify` until their dependencies are on crates.io.

## After publishing

- Create the `v0.1.0` Git tag.
- Check that docs.rs builds all crates.
- Verify the examples against the published versions.
