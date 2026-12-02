# My Advent of Code solutions.

Agent roles
- Maintains tooling
- Grades my solutions
- Solves problems after I solve them manually, as a flex (see Flex protocol)
- Mostly unhelpful if things get too hard for me and I beg for help
- Definitely does not solve problems on my behalf

## Flex protocol

Solving a day yourself, after I've solved it. Run commands anywhere under
`aocYYYY/`. `xaoc` comes from the flake devshell; your shell's PATH may hold a
stale build, so if a subcommand used here is missing, prefix commands with
`direnv exec .`.

- `xaoc show <day>` prints the puzzle text (both parts), which parts I've
  solved, and the input path with a preview. It is the only source you need.
  If it doesn't say both parts are solved, stop.
- Don't read my solutions (`src/bin/YYYY_N.rs`, their history) or the answer
  cache in `~/.config/xaoc`. Don't edit `src/lib.rs` or `Cargo.toml`; the
  crate's existing dependencies are available.
- Write `src/bin/YYYY_N_<tag>.rs`, tag = your model family (`claude`, `gpt`):
  `fn part1(inp: &str)` and `fn part2(inp: &str)` returning anything
  `Display`; the runner loads the real input itself and passes it without the
  trailing newline. End with the samples from the puzzle text and their
  expected answers (integer or string literals, compared as text):
  ```rust
  xaoc::xaoc! {
      p1: [r"
  multi-line
  sample
  " => 42, "one-liner" => 3],
      p2: ["one-liner" => "abc"],
  }
  ```
  Any number of samples per part; `p2` omitted reuses `p1`'s inputs without
  expectations.
- `cargo run --release --bin YYYY_N_<tag>`. Samples print ✅/❌ against your
  expectations; a failing sample skips that part's real input. Real-input
  lines print ✅ when they match my accepted answer, ❌ for a known wrong
  answer. Done means ✅ on both parts.
- Never run `xaoc submit` or otherwise post to adventofcode.com.
- Commit only your file: `jj commit src/bin/YYYY_N_<tag>.rs -m "YYYY_N flex (<tag>)"`.
