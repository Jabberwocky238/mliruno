use super::*;

use mlircontext::Attr;

#[mlir::op(
    "memref.assume_alignment",
    format = "$memref `,` $alignment attr-dict `:` type($memref)",
    traits(Pure, SameOperandsAndResultType, PowerOfTwoAlignment(alignment))
)]
pub struct AssumeAlignmentOp {
    pub memref: ValueId,
    #[attr(int = "i32")]
    pub alignment: Attr,
    pub result: Ty,
}

impl AssumeAlignmentOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("assume_align".into())]);
}
