#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.pop`: pop a given number of levels from the assertion stack
#[mlir::op("smt.pop", format = "$count attr-dict", ods("count" = C::Int { width: 32, sign: Sign::Signless, min: Some(0), cases: None }))]
pub struct PopOp<'a> {
    #[attr(int = "i32")]
    pub count: Attribute<'a>,
}
