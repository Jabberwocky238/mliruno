use super::*;

use mlircontext::Attr;

#[mlir::op(
    "sparse_tensor.crd_translate",
    format = "$direction `[` $in_crds `]` `as` $encoder attr-dict `:` type($out_crds)",
    traits(Index(in_crds, out_crds), CrdTranslate(in_crds, direction, encoder, out_crds))
)]
pub struct CrdTranslateOp {
    #[dtype(is = index)]
    pub in_crds: Vec<ValueId>,
    pub direction: CrdTransDirection,
    pub encoder: Attr,
    pub out_crds: Vec<Ty>,
}
