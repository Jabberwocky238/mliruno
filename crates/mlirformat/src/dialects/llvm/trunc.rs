#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.trunc", format = "$arg ($overflowFlags^)? attr-dict `:` type($arg) `to` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TruncOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[attr(name = "overflowFlags", int = "i32", default = "0", bits = "overflow/, /none=0;nsw=1;nuw=2")]
    pub overflow_flags: Option<Attribute<'a>>,
    pub arg_ty: Type<'a>,
    pub res: Type<'a>,
}
