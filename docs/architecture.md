# Architecture

How the seed's code is laid out. It's one small program with no dependencies, and each module has
one job.

**The modules point down**: each uses only those below it in this table.

| Module | Job |
|---|---|
| [main.rs](../src/main.rs) | Reads files, runs the program, prints its output and saves |
| [options.rs](../src/options.rs) | What the command line asks for |
| [program.rs](../src/program.rs) | The main loop, and the first state |
| [host.rs](../src/host.rs) | Answers requests: the only code that touches the world for a program |
| [machine.rs](../src/machine.rs) | Evaluates code: the four rules and the five primitives |
| [reader.rs](../src/reader.rs) | Text to values |
| [snapshot.rs](../src/snapshot.rs) | Values to a snapshot and back |
| [store.rs](../src/store.rs) | Holds every value |
| [primitive.rs](../src/primitive.rs) | Which primitives there are |

[start.lang](../src/start.lang), the first language's step function, is the only Eldarin code in the
seed.

## What keeps the promises

The [core's promises](spec.md#promises) rest on a few facts about the code, so a change to one of
these is a change to security:

- **The machine never touches the world.** It hands a request back to its caller, and only
  `program.rs` passes one to the host.
- **The store only appends.** A node points only at older ones, which is also why a snapshot can be
  written in one pass.
- **Nothing gives a program the parts of a function.** `split` and `same` treat one as opaque, and it
  shows as `<function>`.
- **Nothing recurses over a value**, so no program can overflow the seed's own stack.
