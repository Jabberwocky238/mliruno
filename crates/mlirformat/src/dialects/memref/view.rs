use super::*;

#[mlir::op(
    "memref.view",
    asm_name = "view",
    format = "$source `[` $byte_shift `]` `` `[` $sizes `]` attr-dict `:` type($source) `to` qualified(type($result))",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ViewOp {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(byte_shift_ty)]
    pub byte_shift: ValueId,
    #[slot(sizes_ty)]
    pub sizes: Vec<ValueId>,
    pub source_ty: Type<'static>,
    #[dtype(is = index)]
    pub byte_shift_ty: Type<'static>,
    #[dtype(is = index)]
    pub sizes_ty: Type<'static>,
    pub result: Type<'static>,
}
