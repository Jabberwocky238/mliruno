#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.llrint", format = "`(` $val `)` attr-dict `:` functional-type($val, $res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct LlrintOp<'a> {
    #[slot(val_ty)]
    pub val: ValueId,
    pub val_ty: Type<'a>,
    pub res: Type<'a>,
}
