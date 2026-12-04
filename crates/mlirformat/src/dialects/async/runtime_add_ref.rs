#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.add_ref`: adds a reference to async value
///
/// The `async.runtime.add_ref` operation adds a reference(s) to async value
/// (token, value or group).
#[mlir::op("async.runtime.add_ref", format = "$operand attr-dict `:` type($operand)", ods("count" = C::Int { width: 64, sign: Sign::Signless, min: Some(1), cases: None }))]
pub struct RuntimeAddRefOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[attr(int = "i64")]
    pub count: Attribute<'a>,
    pub operand_ty: Type<'a>,
}
