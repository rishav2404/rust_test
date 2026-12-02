## Test Driven Dev
- cfg annot. -> stands for configuration
- * -> glob (brings all)
- `#[cfg(xyz...)]` -> conditional compilation attribute

### Create a module:
```rust
mod module_name {
    ....
}
```

### Some points:
- `assert!` -> check if result is true
- `#[should_panic]` -> this attribute make the test to behave reverse (eg, if it fails normally -> it will pass and vice versa). This may have imp. use cases, like if error handling is not working correctly, in that case we can use this to check that.

- use super::*; -> to bring the all code inside the scope of inner module , in here which is `tests`.

- `assert_eq!` -> macro check if left is equal to right. Also shows the value with which it failed -> which help in debugging.

- `assert_ne!` -> opposite to assert_eq macro.

> For running all tests run :
```bash
cargo test
```

> for running specific test, run :
```bash
cargo test specific_test_name
```
eg: cargo test test_greet

- `#![allow(dead_code)]` -> writing any code after this will not give unused warning.

