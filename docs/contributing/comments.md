# Doc comments and comments

What a doc comment (`///` or `//!`) or a comment says, and when it changes. It applies two
[principles](principles.md#solid-and-dry) to comments: each fact has one home, and dependencies
point down.

## What one says

- **What its code does and promises, and why, true whoever calls it.** A doc comment is the code's
  interface: what it gives, what a caller may rely on and what it leaves out, with what the name
  and types don't already say. A comment in a body says why the code is as it is, where the code
  can't say it. Neither walks through how the code works.
- **It names only what its code may know**: its own code, the modules below it
  ([architecture.md](../architecture.md)), and the world it reaches. It never names which code uses
  it. Ask whether the sentence would stay true if every caller changed.
- **A caller's need is said as this code's promise:**

  ```rust
  // Names its caller:
  /// Leaves the output newest first, since `main` turns it around to print it.
  // States the promise instead:
  /// Gives what the program left to print at its end, newest first.
  ```

  Where only the caller's need explains the code and no promise of its own can say it, the reason
  belongs in the caller's doc comment: move it there, unless the caller already says it.
- **Each fact once.** A comment doesn't repeat what its code, name or types say, and doesn't
  restate a fact another module or doc owns: it names the module, or links the doc. No code is
  left commented out.
- **Short.** A one-line summary, then only the detail a reader needs to use the code right.
- **True now.** It never says what the code used to do, or what bug a change fixed:
  [git holds that](principles.md#beyond-solid). Why the code must be as it is stays, told not as
  what once went wrong but as what would go wrong without it.

Keep what only a comment can hold: the reason for an `allow`, an invariant the types can't express,
and a link to the doc that owns a fact.

Tests and scripts sit above `src/` and may name anything in it, but never which hook, job or
code runs them; how to run one, such as a usage line, is its interface.

## When one changes

A doc comment or comment changes when its own code's behavior or promise changes, or when
something it names does. If a change to a caller makes a comment below it false, that comment
names its caller: rewrite it to state its own code's promise, rather than keep it in step.
