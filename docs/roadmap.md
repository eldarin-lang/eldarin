# Roadmap

What the base still lacks, in the order to build it. Each step is done when its check passes.
Layers and larger programs aren't here: they belong in repositories of their own, as
[the first requirement](design.md#requirements) says.

1. **Whatever keeping a syntax library contained needs from the core.** A rewrite rule inserts names
   that are looked up in its user's environment, so a library's rule gets its user's permissions,
   even when the library was built inside a `run`. Names a user typed should use the user's
   permissions, and names a rule inserted the library's. *Check:* a rule from an untrusted library
   can't reveal a name its user holds.
2. **Integers and text values.** *Check:* reading a large file no longer makes one value per
   character.
3. **A memory limit.** *Check:* a program that grows without end stops cleanly.
4. **More host requests**: writing files, then network access, each with an allow list of its own.
   *Check:* contained code can use neither unless everything around it allows it.

Later: giving the characters of a name, once a layer needs them, such as to write values out in a
syntax of its own; a build for WebAssembly, so the language can be tried in a browser; publishing to
crates.io; and compiling to faster code.

## Open questions

- Can the first step be done entirely in the language, since a language reads its own text?
- How should a later layer check a guarantee, such as "no mutable state", against functions made
  before it? One idea is an operation that reports what a function can reach without revealing its
  code.
