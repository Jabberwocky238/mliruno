use super::*;

use mlircontext::Attr;

/// Permute bytes from two 32-bit registers
#[mlir::op(
    "nvvm.prmt",
    format = "$mode $selector `,` $lo (`,` $hi^)? attr-dict `:` type($res)",
    traits(I32(lo, hi, selector, res), Pure, Permute(hi, mode))
)]
pub struct PermuteOp {
    #[dtype(is = i32)]
    pub lo: ValueId,
    #[dtype(is = i32)]
    pub hi: Option<ValueId>,
    #[dtype(is = i32)]
    pub selector: ValueId,
    #[attr(dialect = "nvvm.permute_mode")]
    pub mode: Attr,
    pub res: Ty,
}
