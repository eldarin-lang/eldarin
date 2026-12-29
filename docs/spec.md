# The core

The language the seed runs: its values, its rules, and what it promises. Where this page is
unclear, the code decides, and the page needs fixing. Why the core has these parts is in
[design.md](design.md).

## Text

Text is a list of names that read as numbers, each the Unicode code point of a character: `hi` is
`(104 105)`, a space is `32` and a line break is `10`.

A program starts as text, and [its language](#the-main-loop) decides how that's read. The first
language is written in **items**, which [`parse`](#primitives) reads: names, and lists in round
brackets, `(a (b c))`. White space, a round bracket or a `;` ends a name, and a `;` starts a comment
that runs to the end of its line. The first language has no other syntax.

## Values

Every value is one of four kinds:

- **Name**: an indivisible word, such as `cat`. `5` is also just a name: there are no numbers.
- **Empty**: `()`, which holds nothing and ends every list.
- **Pair**: two values. A list is pairs that end in `()`, so `(a b)` is `a` paired with `(b)`.
  Any other pair prints with a dot, as `(a . b)`. The dot isn't syntax: programs build such a pair
  with `pair`.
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

The primitives are the five functions a program starts with.

| Primitive | What it does | Example |
|---|---|---|
| `(pair a b)` | Puts two values together | `(pair (quote a) (quote b))` gives `(a . b)` |
| `(split v other f)` | Checks whether `v` is a pair. If it is, calls `f` with its two parts. If not, gives `other` | `(split () (quote none) f)` gives `none` |
| `(run budget code names)` | Runs `code`, stopping it after `budget` steps, and reports how it went. The code can use only the `names` it's given | `(run (quote 100) (quote pet) names)` gives `(done cat)`, where `names` says that `pet` is `cat` |
| `(ask request)` | Pauses to ask for something from outside this code, then goes on with the answer | `(ask (quote (print hi)))` asks for `hi` to be printed |
| `(parse text)` | Reads the first item of `text`, and gives it paired with the text left after it, or `()` if there's no item | `(parse (quote (97 32 98)))`, whose text is `a b`, gives `(a 32 98)`: `a`, then the text left |

Each takes its arguments one at a time, so `(pair a)` is a function.

**`split` is how a program chooses.** `other` is evaluated even when `v` is a pair, so code that
should run only when it's needed is wrapped in a function.

**`parse` takes a step for each character it reads**, and fails if it reads a bracket with no
partner, or something that isn't text. If the budget runs out partway, going on starts the item
again, so a budget smaller than the item never gets past it.

### What `run` is given

- **The budget** is a name that reads as a whole number, such as `(quote 100)`, or `()` for all the
  steps left. Evaluating a piece of code is one step, and passing on its value is another, so
  looking up a name takes two. Going on with a stopped run takes one more step for each thing that
  was still waiting, after the first. A nested `run` never uses more than its parent has left.
- **The code** is data, so code written in place is quoted.
- **The names** are the code's whole namespace: the environment it's evaluated in. The caller builds
  that list, as in `(pair (pair (quote pet) (quote cat)) ())`, and none of its own names are added.
  Names the code adds never reach the caller. Code can ask only if it's given `ask`, or a function
  that uses it.

### What `run` reports

```
(done value)
(asked request resume)     call resume with the answer to go on
(paused resume)            the budget is gone: call resume with anything to go on
```

- **A request stops at the nearest `run` around the code that asked.** Whoever called that `run`
  answers it, or passes it on by asking in turn.
- **A failure is the request `(error reason)`**, so whoever runs the code can repair it by
  answering.
- **`resume` gives the code's value, not another report.** It can be called any number of times, and
  goes on from the same place each time. To keep the code contained, call it inside another `run`.
- **When an outer budget runs out during a nested `run`**, the nested one reports `paused` once the
  outer one goes on, even if its own budget was `()`.

## The main loop

A program's state is the list `(source language environment output)`, whose source is the text still
to be read. A language is a list that starts with its **step function**, from a state to the next
state. Until no source is left, the seed calls the current language's step function with the state.
Then it prints the output, which is kept newest first, from the oldest.

**The language reads the source itself**, as much of it as it likes at a time. So a line that
changes the language changes how everything after it is written, and not only what it means.

The first language is `(step)`. Its step function takes the first item, called a line, off the
source, evaluates it in the environment, and calls the result with the remaining state: so **each
line gives a function from state to state**. If no item is left, it leaves the source empty. It's
written in Eldarin, in [first_language.lang](../src/first_language.lang). A language may keep more
after its step function, such as what each character means to it; the seed never reads it.

The first source is the program's files, with a line break between one and the next. The first
environment holds the primitives. Each call to a step function may take 50 million evaluation steps,
and the program ends if it needs more.

## Host requests

A request made with no `run` around it reaches the host, the seed's outermost part:

| Request | Answer |
|---|---|
| `(print x)` | `()`, after printing `x` at once and ending the line |
| `(print-text text)` | `()`, after printing `text` at once, with nothing added |
| `(read-text file)` | `(ok text)` or `(error reason)` |
| `(error reason)` | None: the program ends with that message, cut short if it's long |

Asking to print as text what isn't [text](#text) ends the program. Only a file named with `--read`,
spelled the same, can be read. The reasons are `refused` and `unreadable`. Any other request ends
the program with `host refused`.

## Promises

What every layer above may rely on. [promises.rs](../tests/end_to_end/promises.rs) tests each:

- Functions can't be opened.
- Code sees only the names it was given.
- Values never change.
- Nothing outside the program is reached except through `ask`.
- `run` contains endless loops, failures and requests.

## Known limits

1. **Memory isn't capped.** Steps are, but nothing is freed while a program runs.
2. **The output is lost if the program fails later**, since it's printed only at the end. What
   `print` and `print-text` print isn't affected.
3. **The first language doesn't answer what a line asks while it's evaluated**, an error included.
   It ends the program with `not a function:` and the request, because its step function calls
   whatever `run` reports. A line asks from the function it gives instead, as `(fn state …)`.
4. **A function from contained code is still untrusted**, a `resume` included. Called outside a
   `run`, it spends the caller's budget, and what it asks for goes out as the caller's own request.
5. **Text takes a pair for each character**, which is slow and takes a lot of memory.
6. **A missing bracket is found only when it's reached**, once the lines before it have run.
