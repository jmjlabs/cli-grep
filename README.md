# cli-grep

A POSIX-style regular expression search utility in Rust supporting case-insensitive matching (`-i`), inverted selection (`-v`), line numbers (`-n`), match counting (`-c`), recursive directory traversal (`-r`), and standard Unix exit codes (`0` match, `1` no match, `2` error).

---

## Architecture

```text
  pattern + flags --> [ RegexBuilder (DFA/NFA engine) ]
                                  |
  paths / stdin ----> [ collect_files() (sorted recursive walk if -r) ]
                                  |
                                  v
                     [ grep_reader() streaming loop ]
                       re.is_match(line) ^ invert_match
                                  |
                                  v
                     [ Formatter: file:line:text | count ] -> stdout
                     [ ExitCode: 0 (hit) | 1 (miss) | 2 (err) ]
```

---

## Module Responsibilities

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | Pattern compilation, streaming line matcher (`grep_reader`), deterministic directory walker (`collect_files`), and unit tests. |
| `src/main.rs` | `clap` CLI options, stdin vs. file routing, filename prefix rules, and POSIX `0`/`1`/`2` exit codes. |
| `tests/cli.rs` | Subprocess tests for exit codes `0`/`1`, `-i`, `-n`, and `-r` recursive directory traversal. |

---

## Design Decisions & Trade-Offs

- **Linear-Time Regex Engine (`regex` crate):** Uses Rust's finite-automaton regex engine, guaranteeing `O(N)` worst-case matching per line with zero catastrophic backtracking (ReDoS-proof).
- **Deterministic Recursive Ordering:** `walk_dir` sorts directory entries by path before descending so output order is reproducible across filesystems and CI environments.
- **Standard POSIX Exit Code Contract:** Returns `0` when at least one line matches, `1` when zero lines match, and `2` on invalid regex syntax or I/O errors—making `cli-grep` drop-in compatible with shell conditionals (`if cli-grep -q ...`).

---

## Complexity & Performance Profile

| Metric | Complexity / Value | Notes |
| --- | --- | --- |
| Time Complexity | `O(N)` | Guaranteed linear-time matching over `N` input bytes. |
| Space Complexity | `O(L + D)` | Single line buffer `L` + directory traversal stack `D`. |

---

## Usage & Testing

```bash
cargo build --release
./target/release/cli-grep -rn "TODO|FIXME" src/
./target/release/cli-grep -ivc "^#" config.ini
cat server.log | ./target/release/cli-grep -n "ERROR [45]\d\d"

make test && make lint
```

---

## Key Engineering Learnings

- **XOR Simplifies Inverted Matching:** `re.is_match(text) ^ opts.invert_match` handles `-v` cleanly in one expression without branching duplication.
- **Filename Prefixing Depends on Cardinality:** Showing `filename:` automatically when `-r` is active or more than one file is searched matches standard `grep` ergonomics.
