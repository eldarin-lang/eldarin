# Architecture

How the seed's code is laid out. It's one small program with no dependencies, and each module has
one job.

**The modules point down**: each uses only those below it in this table.

| Module | Job |
|---|---|
| [main.rs](../src/main.rs) | Reads files, runs the program and prints its output |
| [options.rs](../src/options.rs) | What the command line asks for |
| [program.rs](../src/program.rs) | The main loop, and the first state |
| [host.rs](../src/host.rs) | Answers requests: the only code that touches the world for a program |
| [machine.rs](../src/machine.rs) | Evaluates code, one step at a time ([below](#the-machine)) |
| [store.rs](../src/store.rs) | Holds every value; [show.rs](../src/store/show.rs) writes one out, and [text.rs](../src/store/text.rs) turns text into a value and back |
| [primitive.rs](../src/primitive.rs) | Which primitives there are, and their names |

[first_language.lang](../src/first_language.lang) is the only Eldarin code in the seed, and is built
into the program. The main loop only calls the current language's step function, so without a first
language nothing could read a program's first line. Being an ordinary value rather than a special
case in Rust, it can be replaced like any other.

## The machine

The machine always does one of two things: evaluate some code, or hand a value to whatever is
waiting for it. What's waiting is a list of frames, kept as data rather than on Rust's own stack, so
a computation can be stopped and gone on with. `machine.rs` holds that loop, and each part of
a step is a file under it:

| File | Job |
|---|---|
| [rules.rs](../src/machine/rules.rs) | The four evaluation rules |
| [primitives.rs](../src/machine/primitives.rs) | What each primitive does |
| [parse.rs](../src/machine/parse.rs) | `parse`: text to names and lists |
| [nested_run.rs](../src/machine/nested_run.rs) | Code inside a `run`: its budget, its report, stopping it and going on |

## What keeps the promises

The [core's promises](spec.md#promises) rest on a few facts about the code, so a change to one of
these is a change to security:

- **The machine never touches the world.** It hands a request back to its caller, and only
  `program.rs` passes one to the host.
- **The store only appends.** A node points only at older ones, and none is ever changed.
- **Nothing gives a program the parts of a function.** `split` treats one as opaque, and it shows as
  `<function>`.
- **Going on with a stopped run shares what was waiting.** Its frames come back one at a time, a
  step each, since copying them all could double them each time.
- **No failure message writes a value out whole.** It uses `Store::brief`, since a value made in a
  few steps can be too long to write out.
- **Nothing recurses over a value**, so no program can overflow the seed's own stack.
