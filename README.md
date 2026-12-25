# NeetCode 150 in Rust

My solutions to the NeetCode 150, written while preparing for interviews.
I solve each problem myself. The docs teach the concepts using different
example problems, so they don't give away the answers. The docs were written
with Claude.

## Layout

- `src/<category>/`: one file per problem, with its tests and usually a short
  explanation of the approach and its complexity
- `docs/<category>/`: concept notes to read before solving

## Notes

- Arrays & Hashing: [foundations](docs/arrays_and_hashing/01_foundations.md),
  [patterns](docs/arrays_and_hashing/02_patterns.md)

## Running the tests

```sh
cargo test                  # everything
cargo test group_anagrams   # one problem
```
