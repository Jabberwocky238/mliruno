use super::*;

#[mlir::op(
    "memref.view",
    asm_name = "view",
    format = "$source `[` $byte_shift `]` `` `[` $sizes `]` attr-dict `:` type($source) `to` qualified(type($result))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, View(source, sizes, result))
)]
pub struct ViewOp {
    pub source: ValueId,
    #[dtype(is = index)]
    pub byte_shift: ValueId,
    #[dtype(is = index)]
    pub sizes: Vec<ValueId>,
    pub result: Type<'static>,
}
