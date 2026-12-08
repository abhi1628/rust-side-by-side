# Why is it called Rust?

## A broken elevator

In 2006, Graydon Hoare was a programmer at Mozilla living in Vancouver. One day he came home to find the elevator in his apartment building out of order. Its software had crashed. He lived on the 21st floor.

Climbing the stairs, he was annoyed in a very specific, very programmer way: elevator software is written in C or C++, and crashes like that are very often memory bugs. A pointer to something that's already been freed. A buffer written one byte too far. We'd known how to make languages that rule those out for decades, but they all came with a garbage collector, and you don't put a garbage collector in an elevator controller.

So he started designing a language that would be as fast and low-level as C++, without the memory bugs, and without a garbage collector. That evening's side project became Rust. (He told this story to MIT Technology Review in 2023; it's worth reading the whole piece, linked below.)

## The fungus

The name isn't about corroded metal. Hoare named it after the **rust fungi**, a group of plant pathogens (the order *Pucciniales*) that he has described as "over-engineered for survival". Some of them have life cycles with five different spore stages and two different host plants. They're extremely hard to kill.

A language built to survive in hostile conditions, named after an organism that does exactly that. People also like to point out that "rust" is a substring of "robust", and that the language deliberately uses old, well-tested ideas rather than new ones ("technology from the past come to save the future from itself", as an early slide put it). Hoare has said the name was a bit of all of those.

That's also why Rust programmers call themselves **Rustaceans** and why the unofficial mascot is Ferris, a crab. Crustacean, Rustacean. Ferris has nothing to do with fungi. Nobody minds.

## A short history

| Year | What happened |
|---|---|
| 2006 | Graydon Hoare starts Rust as a personal project. The first compiler is written in OCaml. |
| 2009 | Mozilla officially sponsors the project. It wants a safer language for writing browser engines. |
| 2010 | Rust is announced publicly. The compiler is rewritten in Rust itself ("self-hosting") around 2011. |
| 2012 | Mozilla starts **Servo**, an experimental browser engine in Rust. Servo is where a lot of the language's design got tested against reality. |
| 2013 | Hoare steps down from leading the project. Rust has always been designed by a team and a community, not one person, and this made it official. |
| 2015 | **Rust 1.0**, on 15 May. The promise: code that compiles on 1.0 keeps compiling on every later 1.x. That promise has held. |
| 2016 | Rust tops Stack Overflow's "most loved language" survey for the first time. It has come first in that category (renamed "most admired") every year since. In 2025 it scored 72%. |
| 2017 | Firefox ships **Quantum CSS** (Stylo), a CSS engine written in Rust and taken from Servo. Rust is now running on hundreds of millions of desktops. |
| 2020 | Mozilla lays off a large part of its staff, including most of the Servo team. A lot of people wondered whether Rust would survive without its parent company. |
| 2021 | The **Rust Foundation** is formed by AWS, Google, Huawei, Microsoft and Mozilla. Rust is now owned by nobody and funded by many. |
| 2021 | Google starts accepting Rust in **Android**. |
| 2022 | **Linux 6.1** ships with initial Rust support. It's the first language other than C (and assembly) accepted into the kernel in its 30-year history. |
| 2023 | Microsoft ships Rust code inside the Windows kernel. |
| 2024 | The US White House Office of the National Cyber Director publishes a report urging the software industry to move to memory-safe languages. |
| 2025 | Google reports that memory-safety bugs have fallen below 20% of all Android vulnerabilities for the first time, down from the majority a few years earlier, largely because new code is written in Rust. Their estimate: about **1,000x fewer** memory-safety bugs per line in Rust than in their C/C++. |
| 2025 | Linux kernel maintainers agree that Rust in the kernel is **no longer an experiment**. |

## Why does any of this matter to you?

Because "memory safety" sounds academic until you see the numbers. Microsoft and Google have each said that roughly **70%** of their serious security bugs were memory-safety bugs. Those are the bugs Rust's compiler rules out (outside of code explicitly marked `unsafe`).

Python is memory-safe too. That's what the garbage collector buys you. The interesting thing about Rust is that it gets the same guarantee *without* a garbage collector, by checking ownership and borrowing at compile time. That's what lessons 05, 06 and 13 are about, and it's why Rust can go places Python can't: kernels, browsers, embedded devices, game engines, and (chapter two) the inside of nearly every fast Python library you use.

## Sources and further reading

- [How Rust went from a side project to the world's most-loved programming language](https://www.technologyreview.com/2023/02/14/1067869/rust-worlds-fastest-growing-programming-language/), MIT Technology Review, 2023
- [Rust (programming language)](https://en.wikipedia.org/wiki/Rust_(programming_language)), Wikipedia
- [Rust in Android: move fast and fix things](https://blog.google/security/rust-in-android-move-fast-fix-things/), Google, November 2025
- [Rust goes mainstream in the Linux kernel](https://thenewstack.io/rust-goes-mainstream-in-the-linux-kernel/), The New Stack, December 2025
- [Stack Overflow Developer Survey 2025](https://survey.stackoverflow.co/2025/technology/)
- [The Rust Programming Language](https://doc.rust-lang.org/book/), the official book
