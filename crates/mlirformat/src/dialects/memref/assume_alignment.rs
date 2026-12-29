use super::*;

use mlircontext::Attr;

#[mlir::op(
    "memref.assume_alignment",
    asm_name = "assume_align",
    format = "$memref `,` $alignment attr-dict `:` type($memref)",
    traits(Pure, SameOperandsAndResultType, PowerOfTwoAlignment(alignment))
)]
pub struct AssumeAlignmentOp {
    pub memref: ValueId,
    #[attr(int = "i32")]
    pub alignment: Attr,
    pub result: Ty,
}
