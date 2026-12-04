#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.get.active.lane.mask", format = "$base `,` $n attr-dict `:` type($base) `,` type($n) `to` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Integer, K::Integer]))]
pub struct GetActiveLaneMaskOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(n_ty)]
    pub n: ValueId,
    pub base_ty: Type<'a>,
    pub n_ty: Type<'a>,
    pub res: Type<'a>,
}
