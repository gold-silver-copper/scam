# scam

**scam** is a static Lisp embedded in Rust. `scam!` expands S-expressions to Rust items at compile time. Rust checks the types, borrows and lifetimes. There is no interpreter or runtime dependency.

```rust
use scam::scam;

scam! {
    (fn square ((x i32)) i32 (* x x))
    (fn annotate ((s (&mut String))) () (. s push_str "!"))
}

assert_eq!(square(6), 36);
let mut s = String::from("hello");
annotate(&mut s);
assert_eq!(s, "hello!");
```

## Rewrite syntax before Rust type checks it

A `rules` table matches raw token trees in order. `:tt` captures one token or delimited group. Each right-hand side becomes the next input until `(@ expr ...)` emits an expression or `(@ item ...)` emits a declaration.

```rust
use scam::scam;

scam! {
    (rules
        (sum $acc:tt $x:tt $($xs:tt)*) => (sum (+ $acc $x) $($xs)*);
        (sum $acc:tt) => (@ expr $acc))
    (fn total ((x i32)) i32 (@ rewrite (sum 0 x 20 1)))
}

assert_eq!(total(21), 42);
```

The transformation builds nested additions. The value of `x` is not needed until the compiled function runs. Rule tables are local to Rust's macro scope; a later table shadows the earlier one. Recursive rewrites are bounded by rustc's macro recursion limit.

## Getting started

Add `scam = "0.1"` to the dependencies of a Rust 2024 project. Write forms inline or use `include!("program.scam");` for a file containing a `scam! { ... }` invocation. Functions use `(fn name ((parameter type) ...) return-type body ...)`. The last expression is the result. Use `(. object method args...)` for methods, `(call path::to::function , argument)` for paths and `(:: Vec<char>)` for a Rust type.

This is experimental syntax for **trusted source**, not a sandbox. It includes explicit unsafe and foreign-function forms. A program has the privileges of the resulting Rust executable.

The [μEmacs example](https://github.com/gold-silver-copper/scam/tree/main/examples/muemacs) in the repository is a native GNU/Linux editor written in scam. The editor is not required to use the language.

## License

Licensed under either the [MIT License](LICENSE-MIT) or the [Apache License, Version 2.0](LICENSE-APACHE), at your option.
