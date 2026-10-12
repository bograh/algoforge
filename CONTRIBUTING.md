# Contributing

Each algorithm is added in its own pull request and lives in
`src/<category>/<name>.rs`.

A new module should:

1. Start with a module-level doc comment describing the algorithm and its complexity.
2. Use only the standard library.
3. Include a `#[cfg(test)] mod tests` block covering normal and edge cases.
4. Include at least one doc example on the public API.
5. Add a runnable example at `examples/<category>_<name>.rs`.
6. Be listed in `docs/ALGORITHMS.md` and in the `Unreleased` section of `CHANGELOG.md`.

Before opening a pull request run:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/),
scoped by category, e.g. `feat(sorting): implement merge sort`.
