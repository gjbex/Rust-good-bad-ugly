# Source code

Examples for the training material.


## What is it?

`cpp-pitfalls`: contains small C++ programs that deliberately exhibit memory
safety, concurrency, and numeric conversion problems Rust is designed to
prevent or make explicit in safe code.

1. `hello-world`: trivial hello world application, intended to illustrate
   tooling and the build process.
1. `hello-clap`: a simple command line application using the `clap` crate,
   intended to illustrate how to use external dependencies and handle command
   line arguments.
1. `numerical-function`: illustrates how to define a function, loop over
   integer values, convert types, and format output.
1. `math`: illustrates integer and floating-point arithmetic operators,
   Euclidean integer division, and mathematical functions defined for
   floating-point values.
1. `control-flow`: illustrates conditional execution with `if` and `else`,
   repetition with `while`, and simple `for` loops over integer ranges.
1. `mutable-variables`: illustrates how to declare mutable variables.
1. `basic-types`: illustrates the use of basic types: integers, floating point,
   booleans, characters, and address types.
1. `complex-numbers`: illustration of how to use `num-complex` crate to work
   with complex numbers.
1. `units`: illustrates how to use the `uom` crate to convert command-line
   `f64` values into typed physical quantities such as `Length` and `Time`.
1. `no-double-promotion`: illustrates that double promotion does not occur in
   Rust, and that the type of a floating point literal is determined by the
   context in which it is used.
1. `enum-match`: illustrates how to define an enum and use pattern matching to handle
   different variants.  Also introduces documentation and unit testing.
1. `user-defined-trait`: builds on `enum-match` by defining a quadrature trait,
   implementing it for multiple integration methods, and selecting a trait
   object at run time.
1. `copy-vs-move`: illustrates the difference between moving an owned vector
   and borrowing its contents through a slice.
1. `mutable-borrowing`: illustrates how to borrow a mutable reference to a
   variable, and the rules that govern mutable borrowing.
1. `borrowing-vectors`: demonstrates borrowing vector data as slices and
   checking the computed mean before an in-place normalization.
1. `structs-and-methods`: illustrates how to define a struct, implement methods
   on it, and use it in a simple application.
1. `error-handling`: illustrates how to handle errors using the `Option` and
   `Result` types and the `?` operator.
1. `generic-structs`: illustrates how to define a generic struct and constrain
   methods with trait bounds.
1. `generic-numerics`: illustrates how to use `num-traits` for generic numeric
   conversions and how to keep running statistics in a generic numeric struct.
1. `traits`: illustrates how to implement standard traits such as `Index`,
   `IndexMut`, `Display`, and `TryFrom` for a custom type.
1. `smart-pointers`: illustrates how to use `Box<T>` to define a recursive
   binary tree, separate a general tree data structure from binary-search-tree
   algorithms, encapsulate mutation with crate-private methods, implement
   `Display`, and derive `serde` serialization traits for recursive data.
1. `iterators`: illustrates how to use iterators to process collections of data.
1. `random-numbers`: illustrates how to use the `rand` and `rand_distr` crates
   to generate random numbers.
1. `hashmap-hashset`: illustrates how to use `HashMap` and `HashSet`, share
   code between multiple binaries with a library target, and process files with
   buffered readers and writers.
1. `strings`: illustrates how to process text line by line, work with owned
   `String` values and borrowed `&str` slices, parse timestamped records with
   `chrono`, and aggregate parsed data without loading the full input file into
   memory.
1. `structural-matching`: variant of `strings` that illustrates structural
   matching by pattern matching on `split_once` results when parsing
   `key: value` record fields.
1. `polars-data-analysis`: an extended tabular-data example that uses lazy
   Polars queries to join patient metadata and measurements, handle missing
   values, derive columns, compute grouped statistics, inspect the optimized
   query plan, and optionally write Parquet output.
1. `heat-diffusion`: a two-dimensional stencil example with naive,
   `ndarray`-oriented, and TOML-configured implementations. It illustrates
   `Array2`, slicing, mutable views, `Zip`, double buffering, broadcasting,
   tagged configuration variants, numerical unit tests, and
   behavior-preserving refactoring.
1. `svd`: uses `ndarray` and OpenBLAS-backed `ndarray-linalg` to compute a
   singular value decomposition, reconstruct a rectangular matrix with matrix
   multiplication, and measure the floating-point reconstruction error.
1. `hdf5-snapshot`: an extended scientific-data example that stores an
   `ndarray` temperature field, coordinate arrays, and metadata in HDF5. It
   demonstrates groups, attributes, chunking, compression, full-array
   round trips, and direct hyperslab reads through a high-level native wrapper.
1. `cpp-interpolation-ffi`: wraps an included C++ linear-interpolation library
   for which no `-sys` crate exists. It compiles the native sources with
   `build.rs`, exposes the C++ class through a stable C facade and opaque
   handle, translates status codes into Rust errors, and owns cleanup with
   `Drop`.
1. `fftw-ffi`: wraps FFTW's raw C API in a safe slice-based Rust interface,
   detects known frequencies in a synthetic signal, validates the normalized
   inverse transform, and optionally writes the signal and its one-sided power
   spectrum as CSV for a Python visualization helper.
1. `fftw-safe`: performs the same FFTW workflow and produces the same CSV
   output through the high-level `fftw` crate, illustrating how an existing
   safe wrapper removes application-owned raw pointers, allocation cleanup,
   and plan-lifetime invariants.

`julia-set`: Julia set  implementations illustrating diverse aspects of Rust
programming.

`n-body-simulation`: softened gravitational n-body simulation that combines
structs, methods, random initialization, command-line parameters, CSV output,
numerical time integration, and Python visualization.  This can serve as an
integrated numerical example after the smaller feature-focused examples.
