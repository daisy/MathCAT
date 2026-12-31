# Agent Notes (MathCAT)

Purpose: fast orientation for coding agents. try to keep low overlap with README.md etc., 
but add common mistakes of AI agents here instead.

## Project Scope
- MathCAT converts MathML to speech, braille, and navigation output.
- Core flow: `set_mathml()` -> `canonicalize.rs` -> optional `infer_intent.rs` -> `speech.rs` / `braille.rs`.

## Rules System (`Rules/`)
- YAML rules are loaded at runtime by domain:
- Common per-language files:
  - `ClearSpeak_Rules.yaml`, `SimpleSpeak_Rules.yaml`
  - `SharedRules/`, `unicode.yaml`, `unicode-full.yaml`, `definitions.yaml`
- `Languages/navigate.yaml` is shared by all languages and has no words in it: they are in each language's `definitions.yaml` (`Phrases`, `PartNames`, `ColumnsPlace`). (A language's own `navigate.yaml`, such as the one for the `zz` test language, would be found first.) `NavigationParts` (English part names, the keys of `PartNames`) is in `Rules/definitions.yaml`.
- `Languages/calculus.yaml` is also shared and has no words in it. So far, it has the rules for derivatives (dy/dx, d/dx y, the same with "∂", and ∂ₓ y, any order). Each language's `SharedRules/calculus.yaml` includes it, and must itself be included before the language's rules for fractions. The words are in the `derivative...` and `partial...` entries in `Phrases`. If a language needs a rule of its own (e.g., Polish), put it before the include.
- In a rule, `pronounce: "Name"` uses the entry with that name in `Pronunciations` in the language's `definitions.yaml`, so shared rules can use a pronunciation (e.g., the "-th" in "n-th"). An entry has only `text` and (optionally) `ipa`; `tts.rs` converts the IPA for the speech engine or falls back to `text`.
- If an intent gets speech rules of its own that need a certain number of arguments, add it to `IntentArgumentCounts` in `Rules/definitions.yaml` (used for all languages). If only some languages have such a rule, check `count(*)` in its `match` instead. Otherwise, a wrong `intent` from an author gives an error or loses arguments.
- In navigation rules, the command echo (`SayCommand`) comes before any other speech (e.g., "move down; row 2; plus 45").
- Braille for a single character that depends on its context goes in the braille code's `unicode.yaml`, not in `*_Rules.yaml`: `unicode.yaml` is a hash table lookup, but rules are tried one after another, so each extra rule slows down every leaf. Use a rule only if elements that aren't leaves are involved. In an entry whose key has several characters (e.g., `"|∣"`), the XPath must use `self::*` instead of `.` because `.` is replaced by the character.
- `build.rs` can bundle rules into `rules.zip` when `include-zip` is enabled (always the minimized tree). The `lang-*` / `braille-*` features (all on by default via `rules-all`) choose which `Languages/` and `Braille/` directories it embeds; every rules directory needs a feature listed in `lang-all` / `braille-all`, and `build.rs` fails without one. Shared zipper: `src/rules_archive.rs`, invoked as `cargo run --bin package-rules -- Rules <output> [--minimize]`.
- From-braille parsers (`src/parser/*.rs` notations) are opt-in via `from-braille-*` (umbrella `from-braille`). Each notation feature enables internal `from-braille-impl` for shared gates. `build.rs` panics if a parser `.rs` is missing its feature / `from-braille` list entry. Each notation's reverse symbol table is `src/parser/<notation>_symbols.rs`; `build.rs` skips `*_symbols.rs` in that check. UEB, Nemeth, ASCIIMath, and LaTeX are PEG grammars (the `peg` crate) over `limit::Limited`, which stops a parse that takes too many steps; read "Time and the step limit" and the code's part of `src/parser/architecture.md` before changing them. A choice that reads a construct and then fails makes the time exponential in the nesting; check with the `long_*_is_fast` tests in `tests/from_braille_recovery.rs`.
- The siunitx lists (`SiunitxUnits`, `SiunitxPrefixes`, `SiunitxAbbreviations`) in `Rules/Braille/LaTeX/definitions.yaml` are generated from the English unit names by `uv run --project PythonScripts python PythonScripts/siunitx_units.py`; edit the script, not the lists.
- CI packages `Rules.zip` (verbatim) and `Rules-minimized.zip` (comments stripped from `Languages/**/unicode.yaml` and `unicode-full.yaml` only). Each language/braille subdir is stored as `<name>/<name>.zip`; top-level and `Intent/` YAML stay loose. Inner language zips use BZIP2; the outer downloadable archive uses DEFLATE so `unzip` works. Both omit `Languages/zz`; the `test-rules-package` job restores `zz` from git after unzip so unit tests still run against release-like archives.

## Translation Conventions
- `t:` means untranslated or unverified.
- `T:` means translated and verified.
- don't demote from `T:` to `t:` unless instructed to.
- In `definitions.yaml`, a value is marked the same way with a YAML tag: `"key": !t "value"` (unverified) or `!T` (verified).
- tool for comparing rules across languages: `uv run --project PythonScripts audit-translations <language-code>`
- To seed a new speech language (first AI-generated version with tests for review), follow the skill in `.agents/skills/seed-language/SKILL.md`.

## Python Tooling (`uv`)
- `uv` is the Python dependency and project manager for repo tooling. Use `uv run <command-name>`
- discuss new packages before adding them. use `uv add <package-name>` and `uv sync` on confirmation
- In sandboxed runs, if needed:
  - set `UV_CACHE_DIR=/tmp/uv-cache`
  - rerun with escalated permissions if macOS `system-configuration` panics occur.
- self-validate appropriately with: `uv run pytest`

## Agent Instructions
- Do not mirror README content here; keep guidance agent-specific.
- All files you produce or edit (Python, shell scripts, YAML, Rust, etc.) must use UTF-8. MathCAT uses many characters outside the ASCII range.
- On Windows, write MathCAT files with Python `Path.write_text(..., encoding="utf-8")` or `json.dump` with `encoding="utf-8"`, not `Out-File` or `>` (the PowerShell default is not UTF-8), and use `sys.stdout.reconfigure(encoding="utf-8")` in Python scripts that print braille.
- Avoid broad formatting sweeps; do not run `cargo fmt` in this repo.
- In Rust, put logical connectives (`&&`, `||`) at the end of the line, before any comment. Do not start a continuation line with `&&` or `||`. Include this in every plan that touches Rust.
- Keep code/rule changes focused and validate with targeted tests first: `cargo test <relevant-tests>`
- Do **not** change test goldens (expected braille/speech/nav strings) unless the user explicitly says to. Prefer fixing code/rules to match existing goldens; if a golden looks wrong vs the spec, ask before editing it.
- Read-only git commands (`git log`, `git show`, `git diff`, `git blame`, `git status`) are fine without asking.
  Do not run git commands that change state (commit, push, checkout, reset, stash, rebase, branch changes, etc.) unless explicitly asked.
- Rust: always use explicit `return` in functions (no trailing-expression returns).
- Rust: for even/odd or multiple-of-two checks, use `is_multiple_of(2)` instead of `% 2 == 0`.
- Rust: use nested functions when appropriate, and put them after the main body of the enclosing function.
- Rust: after any change, run `cargo clippy --all-targets` and fix the warnings.
- Rust: also check that the code compiles with `--features no-unsafe` (`cargo check --all-targets --features no-unsafe`); CI builds with it. There is no need to run the tests with it. Text and names have a different type there (not `&str`), so use `as_str!(…)` or `as_text` instead of assuming `&str`.
- Rust coverage is in `target/coverage/`.
- When working with GitHub, e.g. looking at PRs and issues, check if the GitHub CLI is installed (`gh --version`).
- When writing tests, add a brief description explaining the purpose and expected behaviour. Avoid complex setups like using heavily parameterized tests (eg `@pytest.mark.parametrize` for Python)
- `tests/FromBraille` (braille input; on the `braille-parser` branch until it is merged): expect the same MathML as the `tests/braille` test with the same name. If braille can't express a difference, write an equivalent by hand and say why in a comment. Never paste in what the parser produced.
- Tests that come from SRE (`tests/braille/Nemeth/SRE_*.rs`): SRE's braille is buggy. If one contradicts the braille books, delete the test instead of ignoring it or changing MathCAT, and tell the user which rule in the book it contradicts. This is an exception to the rule about goldens.
- The tests in `augenbit.rs` come from a German site, so "," in a number is the decimal separator. Set `DecimalSeparators` to "," and `BlockSeparators` to ". " in those tests; it isn't a list or a parser bug.

## Pull Requests
- `CONTRIBUTING.md` asks people to write their PR descriptions themselves, with AI-generated text in a labeled block at the end.
- When you write or update a PR description, end it with a release note, and point it out to the user so that they can check it:
  > **Release note:** "∃!" is read as "there exists a unique" instead of "there exists factorial".
- After the merge, `.github/scripts/release_notes.py` uses it to update the release notes for `main` (`main.md` on the branch `release-notes`). Don't edit those in the PR.
- Write one or two short sentences for people who use speech or braille, not for programmers: what is different for them, with a short example if it helps. Name functions or preferences only if programs that call MathCAT have to know about them.
- Write `none` if nobody who uses or calls MathCAT would notice: refactoring, tests, docs, tools, CI, dependency updates. Also write `none (also in rc-X.Y.Z)` if the same change is made on the current beta or rc branch, because it is then in that release's notes.
- If the PR extends, changes, or undoes an earlier one, say which: "(extends #1375)", "(undoes #1266)". Then that PR's note can be changed instead of adding a second one.

## Fuzzing (`fuzz/` + cargo-fuzz)
- Install: `cargo install cargo-fuzz`, use a **nightly** toolchain (`rustup run nightly cargo fuzz …`).
- **Dictionary:** `fuzz/mathml.dict` is passed to libFuzzer as `-dict=mathml.dict` (path relative to the `fuzz/` crate). It lists MathML 4 presentation elements and attributes to improve coverage.
- **Harness:** `fuzz/fuzz_targets/fuzz_target_1.rs` calls `set_mathml`, then (on success) `get_spoken_text`, `get_braille` (with `""` and a lossy tail id), `do_navigate_command` with valid command names from `src/navigate.rs` `NAV_COMMANDS`, then speech/braille again.
- **CI:** `.github/workflows/fuzz.yml` builds `fuzz_target_1` with default and `--features no-unsafe`, runs with `mathml.dict` and **`corpus/fuzz_target_1`** (repo: `fuzz/corpus/fuzz_target_1`). Push/PR smoke runs use that committed corpus only (`-max_total_time=60` each) and only when `src/`, `fuzz/`, `Rules/`, `Cargo.toml`, `Cargo.lock`, `build.rs`, or the workflow file changes. The shared corpus cache is restored and saved on the weekly schedule (3600s per configuration) and on manual runs (1800s). Weekly runs also **minimize the corpus** (`cargo fuzz cmin`). libFuzzer replays the whole corpus before `-max_total_time` applies, so push/PR must not restore the cache. Workflows use **`actions/checkout@v5`**, **`actions/cache@v5`**, **`actions/upload-artifact@v7`**, and **`actions/download-artifact@v8`** (Node 24 runtimes).
- **Crash artifacts:** uploaded as GitHub Actions artifacts (90-day retention) on any fuzz failure. Download them from the failed workflow run's "Artifacts" section.
- **Regression tests from crashes:** run `python PythonScripts/fuzz_to_test.py` (optionally pass artifact paths; defaults to `fuzz/artifacts/fuzz_target_1/`). This appends `#[test]` functions to `tests/fuzz_regressions.rs`, deduplicating by content hash. Tests call `set_mathml` + `get_spoken_text` + `get_braille` on the crash input.
- **Coverage:** weekly CI runs `cargo fuzz coverage` against the corpus, then produces an HTML report via `llvm-cov show`. The report is uploaded as the **`fuzz-coverage-report`** Actions artifact (30-day retention). Download and open `index.html` to see which source lines the fuzzer has reached.
- **Windows:** prefer **WSL** for local `cargo fuzz` (ASAN/libFuzzer); CI runs on `ubuntu-latest`.
