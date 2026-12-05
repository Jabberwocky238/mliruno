//! mlirformat without its default features (no `std`, no dialect but `builtin`) reads and writes a
//! module:
//! `cargo test -p mlirformat --no-default-features --test nostd`. (That the crate builds for a
//! target without `std` is `cargo build -p mlirformat --no-default-features --target <target>`.)

mod common;

/// What mlir-opt 23.1.5 writes back for a module of builtin ops alone
const MODULE: &str = "module {
  module @inner {
  }
  %0 = unrealized_conversion_cast to i32
}
";

#[test]
fn one_thread_round_trip() {
    let (ssa, aliases) = mlirformat::parse::<common::Upstream<'_>>(MODULE).expect("parse");
    assert_eq!(mlirformat::print(&ssa, &aliases, false).unwrap(), MODULE);
}
