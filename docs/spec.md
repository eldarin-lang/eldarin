# The core

The language the seed runs: its values, its rules, and what it promises. Where this page is
unclear, the code decides, and the page needs fixing. Why the core has these parts is in
[design.md](design.md).

## Text

A program is names and lists in brackets, `(a (b c))`, parted by brackets and white space. A `;`
starts a comment that runs to the end of its line. There's no other syntax.

## Values

- **Name**: an indivisible word, such as `cat`. `5` is also just a name: there are no numbers.
- **Pair**: two values. A list is pairs that end in the empty value, `()`.
- **Function**: sealed, so it can be called but never looked into. Functions written with `fn`,
  primitives, and stopped computations are all functions.

Values never change, and refer only to older values, so none contains itself.

## Evaluation

1. A **name** is looked up in the environment, a list of `(name . value)` pairs, newest first.
2. `(quote x)` gives `x` itself, unevaluated.
3. `(fn x body)` makes a function of one argument, which remembers its environment.
4. `(f a b)` evaluates `f`, then takes the arguments from left to right: each is evaluated, then
   the function so far is called with it.

The empty value and functions evaluate to themselves. `quote` and `fn` are fixed words at the head
of a list, whatever the environment says.

## Primitives

| Primitive | Result |
|---|---|
| `(pair a b)` | A new pair |
| `(split v other f)` | If `v` is a pair, `f` called with its two parts. Otherwise `other` |
| `(same a b x y)` | `x` if `a` and `b` are the same name, or both `()`. Otherwise `y` |
| `(run budget code env)` | Evaluates `code` in `env` within a budget of steps, and reports how it went |
| `(ask request)` | Stops, and passes `request` to whoever runs this code. Its value is their answer |

Each takes its arguments one at a time, so `(pair a)` is a function. Both `x` and `y` of `same`
are evaluated, so code that should run only one wraps each in a function.

### What `run` reports

```
(done value)
(asked request resume)     call resume with the answer to go on
(paused resume)            the budget is gone: call resume with anything to go on
```

- **A failure is the request `(error reason)`**, so whoever runs the code can repair it by
  answering.
- **The budget** is a whole number, or `()` for all the steps left. A nested `run` never uses more
  than its parent has left.
- `resume` can be called any number of times, and goes on from the same place each time.

## The main loop

A program's state is the list `(source language environment output)`. A language is a list whose
first item is its **step function**, from a state to the next state. Until no source is left, the
seed calls the current language's step function with the state. Then it prints the output, which is
kept newest first, from the oldest.

The first language is `(step)`. Its step function takes the first line off the source, evaluates it
in the environment, and calls the result with the remaining state: so **each line gives a function
from state to state**. It's written in the language itself, in
[first_language.lang](../src/first_language.lang). A language may keep more after its step function, such as rewrite
rules; the seed never reads it.

The first environment holds the five primitives. Each call to a step function may take 50 million
evaluation steps, and the program ends if it needs more.

## Host requests

A request that no `run` takes reaches the host, the seed's outermost part:

| Request | Answer |
|---|---|
| `(print x)` | `()`, after printing `x` at once |
| `(read-text file)` | `(ok characters)`, a list of one-character names, or `(error reason)` |
| `(read-code file)` | `(ok lines)`, the file read as a program is, or `(error reason)` |
| `(error reason)` | None: the program ends with that message |

Only a file named with `--read`, spelled the same, can be read. The reasons are `refused`,
`unreadable` and, for code, `bad-code`. Any other request ends the program with `host refused`.

## Snapshots

`--save` writes the last language and environment as text, one value a line, each pointing only at
earlier lines by their number from 0. The last line is the whole, `(language environment ())`.
`--from` loads it without running anything again. Stopped computations are saved like any value.

| Line | Value |
|---|---|
| `name 99,97,116` | The name with these Unicode code points |
| `empty` | `()` |
| `pair a b` | A pair |
| `fn param body env` | A function |
| `prim n arguments` | The primitive at place `n` in the table above, from 0, and its arguments so far, newest first |
| `rest first waiting` | A stopped computation |

## Promises

What every layer above may rely on. [promises.rs](../tests/end_to_end/promises.rs) tests each:

- Functions can't be opened.
- Code sees only the names it was given.
- Values never change.
- Nothing outside the program is reached except through `ask`.
- `run` contains endless loops and failures.

## Known limits

1. **Memory isn't capped.** Steps are, but nothing is freed while a program runs.
2. **Snapshots are trusted.** `--from` checks that a file is well formed, not who made it: a
   tampered one can hold any language. There's no format version or hash.
3. **The output is lost if the program fails later**, since it's printed only at the end. `print`
   isn't affected.
4. **An error in a line under the first language is wrapped**, as
   `not a function: (error …)`, because its step function calls whatever `run` reports.
5. **A function from contained code is still untrusted.** Calling it outside its `run` spends the
   caller's budget.
6. **Text is a list of one-character names**, which is slow and takes a lot of memory.
