use super::*;

#[mlir::op(
    "memref.assume_alignment",
    asm_name = "assume_align",
    format = "$memref `,` $alignment attr-dict `:` type($memref)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType, PowerOfTwoAlignment(alignment))
)]
pub struct AssumeAlignmentOp {
    pub memref: ValueId,
    #[attr(int = "i32")]
    pub alignment: Attribute<'static>,
    pub result: Type<'static>,
}
