use super::*;

/// Permute bytes from two 32-bit registers
#[mlir::op(
    "nvvm.prmt",
    format = "$mode $selector `,` $lo (`,` $hi^)? attr-dict `:` type($res)",
    traits(I32(lo, hi, selector, res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, Permute(hi, mode))
)]
pub struct PermuteOp {
    #[dtype(is = i32)]
    pub lo: ValueId,
    #[dtype(is = i32)]
    pub hi: Option<ValueId>,
    #[dtype(is = i32)]
    pub selector: ValueId,
    #[attr(dialect = "nvvm.permute_mode")]
    pub mode: Attribute<'static>,
    pub res: Type<'static>,
}
