#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.ptrmask", format = "$ptr `,` $mask attr-dict `:` functional-type($ptr $mask, $res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct PtrMaskOp<'a> {
    #[slot(res)]
    pub ptr: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    pub mask_ty: Type<'a>,
    pub res: Type<'a>,
}
