# Testing

How Eldarin is tested, and how to write a test that fits. Tests come first, as
[the principles](principles.md#beyond-solid) say: watch the test fail for the right reason before
you make it pass. **A test changes only when the behavior it tests does**, so it says only what
it's about, and asserts only that.

```sh
cargo test                                     # everything in Rust
cargo test machine                             # tests whose path has this in it
cargo test --test end_to_end                   # only those that run the built program
uv run --project scripts pytest scripts        # the convention checker
```

## Where a test goes

**A behavior is tested where it's decided**, and not again through every step that uses it.

| Kind of test | Where | Tests |
|---|---|---|
| **Unit** | `mod tests`, at the end of the module, or `tests.rs` in the folder of a module split into files | One module's behavior, through its public functions |
| **Promise** | `tests/end_to_end/promises.rs` | A [promise of the core](../spec.md#promises), by a program that tries to break it |
| **Command line** | `tests/end_to_end/command_line.rs` | Options, files, when output is printed, exit codes and messages, as a user meets them |
| **Example** | `examples/<name>.lang` | That it prints exactly what `examples/expected/<name>.txt` holds |
| **Script** | `scripts/test_<script>.py` | A script in `scripts/` |

- **An evaluation rule or a primitive is a unit test of the machine**, in
  [tests.rs](../../src/machine/tests.rs), as a table of code and what
  it comes to.
- **An end-to-end test sees only what a user sees**: what's printed, the exit code, and files. It
  uses nothing from `src/`.
- **A new promise or a way around an old one gets a test before a fix**, and its test is never
  loosened to make a change pass.
- **A new example** needs its file in `examples/expected/`. Read the output before you save it: the
  test only checks that it stays the same.

## How a test reads

- **Its name says what holds**: `code_sees_only_the_names_it_was_given`, not `test_env`.
- **Compare the whole result**, not a part of it, unless the rest isn't what the test is about.
- **A file a test writes goes through `scratch`**, named for the test, since tests run at the same
  time.
