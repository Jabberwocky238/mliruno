#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.push`: push a given number of levels onto the assertion stack
#[mlir::op("smt.push", format = "$count attr-dict", ods("count" = C::Int { width: 32, sign: Sign::Signless, min: Some(0), cases: None }))]
pub struct PushOp<'a> {
    #[attr(int = "i32")]
    pub count: Attribute<'a>,
}
