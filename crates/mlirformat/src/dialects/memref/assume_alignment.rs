use super::*;

#[mlir::op(
    "memref.assume_alignment",
    asm_name = "assume_align",
    format = "$memref `,` $alignment attr-dict `:` type($memref)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct AssumeAlignmentOp {
    #[slot(result)]
    pub memref: ValueId,
    #[attr(int = "i32")]
    pub alignment: Attribute<'static>,
    pub result: Type<'static>,
}
