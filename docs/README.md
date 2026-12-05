The Rust programming language has gained quite some attention as a systems
programming language with strong safety guarantees.  What are its strong
points, its weak points?  Is it a practical language for scientific computing
and data analysis?  Should you learn it, use it?

This training tries to give you some insight into the language and how it
compares to other programming languages used in scientific computing, such as
C, C++, Python, Julia, R, and Fortran, so that you can answer these questions
for yourself.


## Learning outcomes

* Know how to create, build, and run small Rust projects.
* Write scalar numerical expressions with explicit Rust types and check physical dimensions with `uom`.
* Know the main control-flow constructs.
* Understand the basics of ownership, borrowing, and mutation.
* Model data with structs and methods.
* Use traits for reusable abstractions.
* Process collections, iterators, and structured text data.
* Handle missing values and recoverable errors with `Option` and `Result`.
* Organize Rust projects into binaries, libraries, modules, and tests.
* Reproduce a pseudorandom run by recording its generator and seed.
* Explain how Rayon parallelizes the Julia-set grid and check its output against the serial version.
* Compare the runtime of the same Rayon program at different worker counts.
* Relate Rust's ecosystem to scientific-computing workflows.


## Schedule

The course runs for **12 hours over two days**, with a three-hour morning
block and a three-hour afternoon block each day. The 12 hours include breaks
within the blocks. Lunch falls between the blocks.

| Block | Topics | Duration |
| --- | --- | --- |
| Day 1 morning | Build, compute, and control flow. Cargo, debug and release builds, numeric types, and physical units. | 3 hours |
| Day 1 afternoon | Ownership, structs, and traits. Moves, borrowing, mutation, and modelling data. | 3 hours |
| Day 2 morning | Processing data reliably. Collections, iterators, recoverable errors, and numerical tests. | 3 hours |
| Day 2 afternoon | Reproducibility and parallel numerical computing. Seeded randomness, the serial and Rayon Julia-set implementations, and a thread-scaling experiment. | 3 hours |

The instructor explains the concepts, walks through source code, and runs the
experiments. Exercises are available for optional independent practice after
the training. See the [detailed program](https://github.com/gjbex/Rust-good-bad-ugly/blob/main/TRAINING_PROGRAM.md)
for the timings within each block.


## Training materials

The [learning modules](learning-modules/) are available as a website.

The [slide deck](slides/rust-good-bad-ugly.html) is available as a Quarto
RevealJS presentation.

The source code, slide sources, and learning-module Markdown files are
available in the [GitHub repository](https://github.com/gjbex/Rust-good-bad-ugly).

The learning modules also cover additional Julia-set variants, the N-body
simulation, multidimensional arrays and stencils, and native-library
interoperability for independent follow-up.


## Target audience

This training is for you if you want to learn enough Rust to judge whether it
could work for scientific computing, technical software, data-processing tools,
or command-line applications.


## Prerequisites

You will need experience programming in some programming language such as
Python, Julia, R, C, C++, or Fortran.  This is not a training that teaches you
how to program.

If you plan to use Rust in a Linux or HPC environment, you should be familiar
with these as well.

More concretely, participants should already be comfortable with the following:

* variables, expressions, control flow, and writing functions in some other
  programming language;
* basic data structures such as arrays/lists, maps/dictionaries, or sets;
* reading short programs and understanding how data flows through them;
* basic problem decomposition into helper functions or modules;
* compiling or running programs from the command line at a basic level;
* working in a shell environment well enough to edit files, run commands, and
  inspect output;
* reading compiler or interpreter diagnostics well enough to locate the part of
  a program that needs attention.

You do not need prior experience with Rust itself, ownership and borrowing,
traits, Cargo, Rayon, or Rust's scientific-computing ecosystem. Those are part
of the training itself.


### Quick self-assessment

If you can do most of the tasks below in some programming language, you are
likely ready for this training.

* write a function that computes the average of a list of numbers;
* loop over a collection and compute a derived result such as a sum or count;
* use `if`/`else` or a `switch`/`match`-like construct to classify values into
  cases;
* split a program into a few helper functions or files;
* read data from a text file and print a simple summary;
* handle a missing value or invalid input without crashing the whole program;
* read a short program and explain what it does;
* compile or run a small program from the command line;
* make a small change to an existing program and run it again.

If several of these items still feel difficult, the training will probably move
too fast. In that case, it is better to first take a short introductory
programming course.


### Software and access requirements

The live demonstrations run in the instructor's environment. To run examples
independently, use a Linux-style terminal and a Rust toolchain installed with
`rustup`. Some visualizations use Python, the benchmark scripts use `hyperfine`,
and the follow-up linear-algebra and interoperability examples use OpenBLAS and
FFTW development libraries. See the [setup instructions](https://github.com/gjbex/Rust-good-bad-ugly/blob/main/SETUP.md)
for installation and verification commands.


## Level

* Introductory: 30 %
* Intermediate: 50 %
* Advanced: 20 %

These approximate percentages describe the difficulty of the published
materials, including the independent follow-up modules.


## Trainer(s)

  * Geert Jan Bex ([geertjan.bex@uhasselt.be](mailto:geertjan.bex@uhasselt.be))
