use super::*;

#[mlir::op(
    "llvm.intr.masked.gather",
    format = "$ptrs `,` $mask (`,` $pass_thru^)? attr-dict `:` functional-type($ptrs $mask $pass_thru, $res)"
)]
pub struct MaskedGatherOp {
    pub ptrs: ValueId,
    pub mask: ValueId,
    pub pass_thru: Vec<ValueId>,
    #[attr(int = "i32")]
    pub alignment: Attribute<'static>,
    pub res: Type<'static>,
}
