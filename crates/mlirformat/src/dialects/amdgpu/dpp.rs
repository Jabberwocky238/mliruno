use super::*;

use mlircontext::Attr;

/// AMDGPU DPP operation
#[mlir::op(
    "amdgpu.dpp",
    format = "$old $src $kind (`(` $permArgument^ `)`)? attr-dict `:` type($result)",
    traits(I32Attr(row_mask, bank_mask), BoolAttr(bound_ctrl), AnyTypeOf<AMDGPU_IntOrFloatOr1DVectorWidthLeq64>(old, src), Pure, SameTypeOperands, AllTypesMatch(result, old, src), Dpp(kind, perm_argument))
)]
pub struct DPPOp {
    pub old: ValueId,
    pub src: ValueId,
    #[attr(dialect = "amdgpu<dpp_perm")]
    pub kind: Attr,
    #[name = "permArgument"]
    pub perm_argument: Option<Attr>,
    #[attr(int = "i32", default = "0xf")]
    pub row_mask: Option<Attr>,
    #[attr(int = "i32", default = "0xf")]
    pub bank_mask: Option<Attr>,
    #[attr(default = "false")]
    pub bound_ctrl: Option<Attr>,
    pub result: Ty,
}
