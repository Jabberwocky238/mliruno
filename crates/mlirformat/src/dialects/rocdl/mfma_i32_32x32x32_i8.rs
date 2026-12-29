use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.mfma.i32.32x32x32.i8",
    format = "$a `,` $b `,` $c `,` $cbsz `,` $abid `,` $blgp attr-dict `:` functional-type(operands, $res)",
    traits(FixedVectorOfLengthAndType<4, I32>(a), FixedVectorOfLengthAndType<4, I32>(b), FixedVectorOfLengthAndType<16, I32>(c), FixedVectorOfLengthAndType<16, I32>(res), I32Attr(cbsz), I32Attr(abid))
)]
pub struct MfmaI3232x32x32I8Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    #[attr(int = "i32")]
    pub cbsz: Attr,
    #[attr(int = "i32")]
    pub abid: Attr,
    #[attr(dialect = "rocdl<mfma_perm_b")]
    pub blgp: Attr,
    pub res: Ty,
}
