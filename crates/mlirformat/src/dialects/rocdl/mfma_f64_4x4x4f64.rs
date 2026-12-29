use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.mfma.f64.4x4x4f64",
    format = "$a `,` $b `,` $c `,` $cbsz `,` $abid `,` $blgp attr-dict `:` functional-type(operands, $res)",
    traits(F64(a), F64(b), F64(c), F64(res), I32Attr(cbsz), I32Attr(abid))
)]
pub struct MfmaF644x4x4f64Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    #[attr(int = "i32")]
    pub cbsz: Attr,
    #[attr(int = "i32")]
    pub abid: Attr,
    #[attr(dialect = "rocdl<mfma_neg_modifier")]
    pub blgp: Attr,
    pub res: Ty,
}
