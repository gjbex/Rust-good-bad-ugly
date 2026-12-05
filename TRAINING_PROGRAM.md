# Two-Day Training Program

The training runs for 12 hours over two days. Each day has a three-hour
morning block and a three-hour afternoon block, with lunch between them.
The 12 hours include a short break in each block.

The instructor explains the concepts, walks through source code, and runs
selected experiments. Learners can predict outcomes and discuss the results
during the live sessions. The exercises in the learning modules are available
for optional independent practice after the course. Each live block starts
from the repository's reference code.

## Day 1 Morning: Build, Compute, And Control Flow

| Elapsed time | Content | Modules |
| --- | --- | --- |
| 00:00–00:10 | Orientation and motivation | Introduction |
| 00:10–00:50 | Cargo projects, build profiles, and compiler diagnostics | 1 |
| 00:50–01:45 | Numeric types, conversions, and physical units with `uom` | 2 |
| 01:45–02:00 | Break | |
| 02:00–02:45 | Functions, loops, enums, and `match` | 3 |
| 02:45–03:00 | Questions, recap, and time for overruns | |

Show the debug and release builds of the same heat-diffusion program. In the
unit-aware motion example, compare the two numeric results and use the compiler
to catch a dimensional mistake.

## Day 1 Afternoon: Ownership, Structs, And Traits

| Elapsed time | Content | Modules |
| --- | --- | --- |
| 00:00–00:05 | Recap | |
| 00:05–01:10 | Ownership, moves, borrowing, and mutation | 4 |
| 01:10–01:45 | Structs and methods | 5 |
| 01:45–02:00 | Break | |
| 02:00–02:45 | Traits and trait bounds | 6 |
| 02:45–03:00 | Questions, recap, and time for overruns | |

Trace a move, a valid borrow, and a borrow the compiler rejects. Use the
matrix example to show how methods and traits express operations on a type.

## Day 2 Morning: Processing Data Reliably

| Elapsed time | Content | Modules |
| --- | --- | --- |
| 00:00–00:05 | Recap | |
| 00:05–00:50 | Collections, iterators, and text data | 7 |
| 00:50–01:40 | `Option`, `Result`, and error propagation | 8 |
| 01:40–01:55 | Break | |
| 01:55–02:45 | Project organization and numerical testing | 9 |
| 02:45–03:00 | Questions, recap, and time for overruns | |

Walk through an iterator pipeline and a recoverable error. Show how a
numerical test with a tolerance protects behavior when code changes.

## Day 2 Afternoon: Reproducibility And Parallel Numerical Computing

| Elapsed time | Content | Modules |
| --- | --- | --- |
| 00:00–00:25 | Seeded randomness and reproducible runs | 10 |
| 00:25–01:10 | Trace and run the serial Julia-set calculation | 12 |
| 01:10–01:25 | Break | |
| 01:25–02:10 | Trace the Rayon version and compare its output with the serial result | 11 |
| 02:10–02:40 | Measure the effect of Rayon worker count with `hyperfine` | 11 |
| 02:40–03:00 | Synthesis, questions, follow-up, and time for overruns | |

Run the sampler twice with the same seed. For the Julia set, trace the update
for one grid point before running the baseline. Compare the output of the
serial and parallel implementations, then vary worker count on the same
release executable.

## Independent Follow-Up

The [learning modules](learning-modules/index.md) include commands and
exercises for revisiting the live examples independently. Try a new input,
predict the result, and compare it with the program output or compiler
diagnostic.

The other Julia-set variants, the N-body simulation, multidimensional arrays
and stencil computation, and native-library interoperability are available as
follow-up material. See [SETUP.md](SETUP.md) for running examples on your own.
