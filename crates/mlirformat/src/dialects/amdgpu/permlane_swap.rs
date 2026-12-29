use super::*;

use mlircontext::Attr;

/// AMDGPU permlane swap op
#[mlir::op(
    "amdgpu.permlane_swap",
    format = "$src $row_length attr-dict `:` type($result)",
    traits(I32Attr(row_length), BoolAttr(fetch_inactive, bound_ctrl), AnyTypeOf<AnyIntegerOrFloatOr1DVector>(src, result), Pure, AllTypesMatch(result, src), PermlaneSwap(row_length))
)]
pub struct PermlaneSwapOp {
    pub src: ValueId,
    #[attr(int = "i32")]
    pub row_length: Attr,
    #[attr(default = "false")]
    pub fetch_inactive: Option<Attr>,
    #[attr(default = "false")]
    pub bound_ctrl: Option<Attr>,
    pub result: Ty,
}
