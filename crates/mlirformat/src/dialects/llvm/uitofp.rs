#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.uitofp", format = "(`nneg` $nonNeg^)? $arg attr-dict `:` type($arg) `to` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("nonNeg" = C::Unit))]
pub struct UIToFPOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[attr(name = "nonNeg")]
    pub non_neg: bool,
    pub arg_ty: Type<'a>,
    pub res: Type<'a>,
}
