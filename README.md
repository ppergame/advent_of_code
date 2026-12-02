# Advent of Code

## `xaoc` Guide

### Setup
*   **Install/Update**: `xaoc` is managed via `flake.nix`. Ensure `xaoc` is in your dev shell.
*   **Auth**: Add your session token: `xaoc auth add <session-token>`
    *   Get the session cookie from your browser dev tools on adventofcode.com.
*   **Config Dir**: `~/.config/xaoc` (stores tokens, inputs, puzzle text).

### New Year Setup
1.  Sync flake inputs with the system flakes (avoids rebuilding the world):
    `sync-flake-locks --apply ~/projects/nix-home ~/projects/nix-config`
2.  Create `aocYYYY/` by copying the previous year's `Cargo.toml` (rename the
    package, empty `src/lib.rs`), then `cargo upgrade --incompatible` in it.
3.  Add `aocYYYY` to the package list in `flake.nix`.
4.  Session cookies expire; a failing `prepare` is the usual symptom. Re-add
    with `xaoc auth add` (same account replaces the old token).

### Daily Workflow
Run everything inside `aocYYYY/`. Where `[day]` is optional, it defaults to the
latest `src/bin/YYYY_N.rs`.

1.  **Start a day**: `xaoc prepare [day]`
    *   Day defaults to the one after the latest solution. Counts down if it isn't
        unlocked yet.
    *   Fetches puzzle text and input, creates `src/bin/<year>_<day>.rs` with a
        guessed part 1 sample in the `xaoc!` block. The guess (first `<pre>` block,
        last highlighted answer) is often wrong: check it against the puzzle.

2.  **Iterate**: `xaoc watch [day]` (`cargo watch` on the solution; restarts on
    save, so a hung run gets killed) or `xaoc run [day]`. Add `-r` for release.
    Arguments after `--` go to the solution:
    *   `--p1` / `--p2`: run one part.
    *   `--no-sample`: skip samples. `-v`: print sample inputs.
    *   `--input-file <path>`: replace the real input. Such runs aren't recorded.

    Samples run first. A part whose sample misses its expected answer doesn't run
    on the real input. Real-input results are checked against known answers
    (✅ ❌ ❓) and recorded for `xaoc submit`.

    `xaoc show [day]` prints the puzzle text, solved status and input path.

3.  **Submit**: `xaoc submit`
    *   Submits the latest run's result for the first unsolved part. It never
        reruns the solution.
    *   Refuses if the source changed since that run, the part didn't finish, or
        the answer is `0`. Known-bad answers are rejected locally.
    *   When part 1 is accepted, prints the part 2 text and a sample guess to paste
        into `xaoc!`.
    *   Explicit form: `xaoc submit <day> <part> <answer>`.

### Xaoc Macro

Samples per part, each with an optional expected answer (compared as a string):

```rust
xaoc::xaoc! {
    p1: [
        r"
multi-line
sample
" => 16,
        "inline sample" => 11,
    ],
    p2: ["sample without expectation"],
}
```

*   One leading newline and trailing newlines are trimmed from each sample.
*   `p2` defaults to `p1`'s inputs without expectations. `p1: []` disables samples.
*   An empty `xaoc!()` runs the guessed sample without an expectation.
*   Legacy keys still work: `sample_idx` / `sample_idx2` (index of `<code>` on the
    page), `sample` / `sample2`, `no_sample = true`.

### Other Commands
*   **Run all**: `xaoc all [--debug]` runs every solution for the year.
*   **Sync Answers**: `xaoc sync-answers`
    *   Fetches your solved answers from the website and populates local cache.
        Days it fetches also get their cached puzzle text refreshed.
*   **Multi-line answers**: `xaoc map <answer>` maps the last multi-line output
    (ASCII art) to its answer; `xaoc unmap` removes it.
*   **List Tokens**: `xaoc auth list`

### Project Structure
*   `aocYYYY/`: Year-specific crates. `src/bin/YYYY_N.rs` is my solution;
    `YYYY_N_<tag>.rs` is an agent's (see AGENTS.md). Tagged runs aren't recorded
    for `xaoc submit` and are skipped by `xaoc all` and default-day lookup.
*   `xaoc/`: Shared library and CLI tool.
*   `xaoc/fixtures/template.rs`: Template for new day binaries (`prepare` appends the `xaoc!` block).
