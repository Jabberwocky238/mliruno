use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.update.dpp",
    format = "attr-dict $old `,` $src `with` $dppCtrl `,` $rowMask `,` $bankMask `,` $boundCtrl `:` type($src)",
    traits(AllTypesMatch(res, src, old), I32Attr(dpp_ctrl), I32Attr(row_mask), I32Attr(bank_mask), I1Attr(bound_ctrl))
)]
pub struct DPPUpdateOp {
    pub old: ValueId,
    pub src: ValueId,
    #[name = "dppCtrl"]
    #[attr(int = "i32")]
    pub dpp_ctrl: Attr,
    #[name = "rowMask"]
    #[attr(int = "i32")]
    pub row_mask: Attr,
    #[name = "bankMask"]
    #[attr(int = "i32")]
    pub bank_mask: Attr,
    #[name = "boundCtrl"]
    #[attr(int = "i1")]
    pub bound_ctrl: Attr,
    pub res: Ty,
}
