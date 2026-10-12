# algoforge

A dependency-free collection of classic algorithms and data structures in Rust.

Every algorithm lives in its own module, ships with unit tests and doc examples,
and has a runnable example program under `examples/`.

## Layout

| Module | Contents |
| --- | --- |
| `sorting` | Comparison and distribution sorts |
| `searching` | Searching and selection |
| `bits` | Bit manipulation |
| `graph` | Traversal, shortest paths, flows, spanning trees |
| `geometry` | Computational geometry |
| `strings` | Pattern matching and string processing |
| `cipher` | Classical ciphers, encodings, checksums |
| `math` | Number theory and combinatorics |
| `numeric` | Numerical methods, linear algebra, statistics |
| `dp` | Dynamic programming |
| `collections` | Data structures |

The full catalogue is in [docs/ALGORITHMS.md](docs/ALGORITHMS.md).

## Usage

```toml
[dependencies]
algoforge = { git = "https://github.com/bograh/algoforge" }
```

```rust,ignore
use algoforge::sorting::merge_sort::merge_sort;

let mut v = vec![5, 2, 9, 1];
merge_sort(&mut v);
assert_eq!(v, [1, 2, 5, 9]);
```

## Development

```sh
cargo test            # unit tests + doc tests
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo run --example sorting_merge_sort
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for how new algorithms are added.

## License

MIT
