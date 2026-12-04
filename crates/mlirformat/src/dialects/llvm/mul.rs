#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.mul", format = "$lhs `,` $rhs ($overflowFlags^)? attr-dict `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, SameOperandsAndResultType), effects())]
pub struct MulOp<'a> {
    #[slot(res)]
    pub lhs: ValueId,
    #[slot(res)]
    pub rhs: ValueId,
    #[attr(name = "overflowFlags", int = "i32", default = "0", bits = "overflow/, /none=0;nsw=1;nuw=2")]
    pub overflow_flags: Option<Attribute<'a>>,
    pub res: Type<'a>,
}
