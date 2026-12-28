# Roadmap

What the base still lacks, in the order to build it. Each step is done when its check passes.
Layers and larger programs aren't here: they belong in repositories of their own, as
[the first requirement](design.md#requirements) says.

1. **Names to characters and back**, in the core, so a parser and value printing can be written in
   the language. *Check:* a parser in the language replaces `read-code`, which is removed. A small
   reader stays in Rust, only to load the first file.
2. **Whatever keeping a syntax library contained needs from the core.** A rewrite rule inserts names
   that are looked up in its user's environment, so a library's rule gets its user's permissions,
   even when the library was built inside a `run`. Names a user typed should use the user's
   permissions, and names a rule inserted the library's. *Check:* a rule from an untrusted library
   can't reveal a name its user holds.
3. **Integers and text values.** *Check:* reading a large file no longer makes one value per
   character.
4. **Limits and snapshots.** Cap memory, and give snapshots a format version and a secure hash.
   *Check:* a program that grows without end stops cleanly, and a changed snapshot is refused.
5. **More host requests**: writing files, then network access, each with an allow list of its own.
   *Check:* contained code can use neither unless everything around it allows it.

Later: a build for WebAssembly, so the language can be tried in a browser; publishing to crates.io;
and compiling to faster code.

## Open questions

- Can the second step be done entirely in the language once names can be built from characters?
- How should a later layer check a guarantee, such as "no mutable state", against functions made
  before it? One idea is an operation that reports what a function can reach without revealing its
  code.
