# nan-default ![License: MIT](https://img.shields.io/badge/license-MIT-blue) [![nan-default on crates.io](https://img.shields.io/crates/v/nan-default)](https://crates.io/crates/nan-default) [![nan-default on docs.rs](https://docs.rs/nan-default/badge.svg)](https://docs.rs/nan-default) [![Source Code Repository](https://img.shields.io/badge/Code-On%20GitLab-blue?logo=GitLab)](https://gitlab.com/mfairman/nan-default)

## NaN Default Derive Macro

A macro which lets you create structs whose floating-point members
(f32, f64) are initialized as `NAN` rather than `0.0` by default.
That is all.

This can be convenient when using this special state of a floating
point number to designate it as invalid or uninitialized, rather
than wrapping it in an `Option`.

## Example

```rust
use nan_default::NanDefault;

#[derive(NanDefault)]
struct Data {
    a: f32,
    b: f64,
    c: i32,
}

fn basic() {
    let data = Data::default();
    assert!(data.a.is_nan());
    assert!(data.b.is_nan());
    assert_eq!(data.c, 0);
}
```

## TODO:

* Support arrays of floats
* Possibly support struct-in-enums or other interesting types
