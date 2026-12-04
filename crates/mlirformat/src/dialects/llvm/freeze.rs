#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.freeze", format = "$val attr-dict `:` type($val)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct FreezeOp<'a> {
    #[slot(res)]
    pub val: ValueId,
    pub res: Type<'a>,
}
