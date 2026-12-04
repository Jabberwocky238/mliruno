#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.llround", format = "`(` $val `)` attr-dict `:` functional-type($val, $res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct LlroundOp<'a> {
    #[slot(val_ty)]
    pub val: ValueId,
    pub val_ty: Type<'a>,
    pub res: Type<'a>,
}
