#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Insert a number of NOP cycles.
///
/// Example:
/// ```mlir
/// // Insert a no-op.
/// rocdl.s.nop 0
/// ```
#[mlir::op("rocdl.s.nop", format = "attr-dict $count")]
pub struct SNopOp<'a> {
    #[attr(int = "i16")]
    pub count: Attribute<'a>,
}
