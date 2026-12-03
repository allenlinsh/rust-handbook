# Rust handbook

Learn Rust on VSCode with 91 exercises and three quizzes from [Rustlings](https://rustlings.rust-lang.org/). Edit one Rust file at a time. When you save it, Rustlings compiles the file, runs its tests if it has any, and shows the result in the terminal.

## Start

Install [Rust with rustup](https://rustup.rs/). Open this repository in VSCode, open **Terminal → New Terminal**, and run these commands from the repository root.

```sh
cargo install rustlings --version 6.4.0 --locked
rustlings
```

Open the file shown under the progress bar. This checkout includes saved progress. To start with [the introduction](exercises/00_intro/intro1.rs), press `l`, select `intro1`, then press `c`.

| To | In the Rustlings terminal |
| --- | --- |
| Check your edit | Save the exercise file in VSCode |
| Get a hint | Press `h` |
| Continue after a pass | Press `n` |
| Revisit an exercise | Press `l`, select the exercise, then press `c` |

## Exercises

| Sections | What you practice | Quiz |
| --- | --- | --- |
| [00–03](exercises/00_intro/) | Variables, functions and `if` expressions | [Quiz 1](exercises/quizzes/quiz1.rs) |
| [04–11](exercises/04_primitive_types/) | Primitive types, vectors, ownership, structs, enums, strings, modules and hash maps | [Quiz 2](exercises/quizzes/quiz2.rs) |
| [12–15](exercises/12_options/) | `Option`, error handling, generics and traits | [Quiz 3](exercises/quizzes/quiz3.rs) |
| [16–23](exercises/16_lifetimes/) | Lifetimes, tests, iterators, smart pointers, threads, macros, Clippy and type conversions | |

Each section links to readings in [The Rust Programming Language](https://doc.rust-lang.org/book/). After you pass an exercise, Rustlings gives you its [worked solution](solutions/) for comparison. [Exercise-to-chapter index](exercises/README.md) · [Rustlings MIT license](https://github.com/rust-lang/rustlings/blob/v6.4.0/LICENSE)
