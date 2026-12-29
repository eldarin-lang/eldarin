# Eldarin

**Eldarin is a programming language with a base as small as possible, which programs extend as they
run.** The base has four kinds of value, four evaluation rules, five primitives (`pair`, `split`,
`run`, `ask` and `parse`) and one loop. Everything familiar, even variables and `if`, is meant to be
added on top, written in the language itself. This repository is that base: a Rust program called
the **seed**. [eldarin.dev](https://eldarin.dev) is a short introduction.

> **Status: experimental.** The purpose for now is to find out how far this can go. The language
> and its formats change without notice, and there's no release yet.

## Try it

You need [Rust](https://rustup.rs). It fetches the version this repo pins by itself.

```sh
cargo run -- examples/hello.lang
```

A line of a program is one bracketed piece, however many rows it takes, and gives a function from
the program's state to its next state. The state holds the text still to run, the language that
reads it, the variables and the output, so a line can change any of them, even how the lines after
it are written. There's no `define` until a line adds one:

```
((fn define (define (quote define) define)) ...)   ; examples/define.lang has it in full

(define (quote pet) (quote cat))
(define (quote twice) (fn x (pair x (pair x ()))))
```

The [examples](examples) are short, and each shows one thing:

| Example | Shows |
|---|---|
| [hello.lang](examples/hello.lang) | Printing, by asking the host |
| [define.lang](examples/define.lang) | A program that gives itself variables |
| [same.lang](examples/same.lang) | Comparing names, added with `run` |
| [factorial.lang](examples/factorial.lang) | Arithmetic from functions alone |
| [contain.lang](examples/contain.lang) | Running code that loops, fails or asks for too much |
| [language.lang](examples/language.lang) | A program that replaces its own language |
| [block.lang](examples/block.lang) | A block that builds a new syntax, for everything after it |

## The command line

```sh
eldarin first.lang second.lang                    # several files run as one program
eldarin --read notes.txt program.lang             # let the program read notes.txt
```

A program can print, and can read only the files `--read` names. It exits `0` when it ran to its
end, `1` when it couldn't go on, with the reason on stderr, and `2` for a command line it can't
follow.

## More

- [docs/spec.md](docs/spec.md): the language the seed runs, exactly.
- [docs/design.md](docs/design.md): the goal, the principles, and why the core has these parts.
- [docs/roadmap.md](docs/roadmap.md): what the base still lacks.
- [docs/architecture.md](docs/architecture.md): how the seed's code is laid out.
- [CONTRIBUTING.md](CONTRIBUTING.md): the setup, the rules and the checks.

## License

[Apache-2.0](LICENSE).
