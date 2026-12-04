#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.assert`: assert that a boolean expression holds
#[mlir::op("smt.assert", format = "$input attr-dict")]
pub struct AssertOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[dtype(is = "!smt.bool")]
    pub input_ty: Type<'a>,
}
