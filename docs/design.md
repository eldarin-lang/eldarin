# Design

Why Eldarin is built as it is: the goal, the principles that decide what belongs in the core, and
the job each part of it does. What the core does exactly is in [spec.md](spec.md).

## The goal

A universal language format: one tiny base, from which people pick the features they want. Even how
variables are declared and typed is a module, not part of the base. Two images shaped it.
JavaScript's root object is something everything else extends. In Docker, each layer sits on the one
before and is built once.

The language is constructed as the program runs, so earlier lines decide how later lines are read.

**The name** is from Tolkien, whose Common Eldarin is the parent from which other languages grew. It
goes no further: modules, layers and commands get plain names that say what they do.

## Terms

| Term | Meaning |
|---|---|
| Seed | The Rust program: evaluator, storage and host requests |
| Language | A value: a step function, which reads the program's text, and whatever else it keeps for itself |
| Layer | Code that extends the language below it |
| Request | Data passed to `ask`, answered by whoever runs the code |
| Host | The outermost runner, in Rust, which performs real effects |

## Requirements

1. **The base stays minimal.** Anything that can reasonably be built in the language belongs there,
   not in Rust, and so not in this repository.
2. **A program and a language are the same thing.** Any finished program can serve as the language
   for another.
3. **Layers stack in order.** In one run, code that extends the language runs once, and not again
   when a later layer is added, unless the program asks for that.
4. **Permissions can limit any later or inner part of a program**, strongly enough to run untrusted
   code.
5. **The seed is written in a very safe language and does as little as possible.** It's Rust, with
   unsafe code forbidden, and there's no general way to call Rust from the language.

## Choices

These can be challenged with evidence.

- **The host performs an action; the language decides who may ask for it.** The host also keeps an
  allow list of its own, set by the person running the program.
- **Functions are sealed.** Locks and permissions are built on a value that can be used but not
  opened, so there's never reflection on functions.
- **Values never change** and refer only to older ones. That rules out cycles, and lets equal
  values be stored once.
- **Text is a list of numbers, not of letters.** Code can't contain a space, a bracket or a line
  break as a name, but it can contain the number of any character. The cost is that text written in
  code is hard to read.
- **The current language reads the program's text.** If the seed split the text up first, no line
  could change how later ones are written. So the seed knows nothing of lines or blocks, and what a
  block is, or what `{` means, is for a language to say ([block.lang](../examples/block.lang)). The
  cost is that a mistake late in a file is found only when it's reached.
- **Nothing is saved between runs.** A program starts from its files every time. Saving a function
  would write out what it keeps sealed, and loading one would trust whoever last changed the file.
- **Only the state a step function gives back can change the language.** Code it runs can't do so by
  itself, which is what makes a language possible to lock.
- **`ask` stays explicit.** Treating a call to a non-function as a request would save a primitive,
  but an ordinary bug could then turn untrusted data into a request.

## Why the core has these parts

Computing needs only three rules: look up a name, make a function, call a function. That's the
lambda calculus, and [factorial.lang](../examples/factorial.lang) computes with nothing else. Every
other part does a job other than computing:

| Part | Job | Counterpart in theory |
|---|---|---|
| Lookup, `fn`, call | Compute | Lambda calculus |
| `quote`, `pair`, `split` | Treat code as data that can be built, inspected and chosen by | Beyond the pure lambda calculus, which can't look inside its own programs |
| `run` | Turn data into running code, and contain it | Turing's universal machine, with a step counter |
| `parse` | Turn text into code | None: theory starts from code that has been read |
| `ask` | Reach outside | Turing's oracle machine, which consults something external |
| Sealed functions | Keep secrets | Comes with the lambda calculus, whose functions can only be called |

Smaller complete systems exist. [Tree calculus](https://atlas-4vy.pages.dev/specification) has one
operator, and its programs can inspect any program: so nothing can be sealed, and permissions can't
be built on it directly.

### What could be cut

The test for a cut is whether each part left still has one distinct job, not the lowest count. What
a program can add exactly is cut, if that makes the base simpler and doesn't slow programs down more
and more as they grow.

| Part | Finding |
|---|---|
| `eval` | Not needed: it's `run` with no budget, passing requests upward |
| Failure as an outcome of its own | Not needed: it's a request |
| `same` | Not needed: a lookup already compares names, so a program can add it with `run` ([same.lang](../examples/same.lang)). It takes more steps than a primitive would |
| `quote` | Probably removable, since `parse` already gives code as data. Not tried; the first lines would be hard to read |
| `ask` | Removable by treating stuck calls as requests. Rejected as unsafe |
| `pair`, `split` | Kept. Functions can imitate pairs, but then no layer could read code |
| `run` | Kept. No way was found to contain ordinary code without rewriting it first |
| `parse` | Kept. A program could add it with a smaller primitive that only makes names, but that would save nothing: the seed needs all of it to read the first language |
| The names `run` is given | Kept, though a program can add them exactly, by wrapping the code in a function for each. Every line would then supply every earlier name again: in a trial, a program with 1,000 definitions went from 0.1 seconds to 16. It would save no Rust |
