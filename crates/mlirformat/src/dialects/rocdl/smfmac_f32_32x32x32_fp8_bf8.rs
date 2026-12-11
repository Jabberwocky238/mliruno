use super::*;

#[mlir::op(
    "rocdl.smfmac.f32.32x32x32.fp8.bf8",
    format = "$a `,` $b `,` $c `,` $index `,` $cbsz `,` $abid attr-dict `:` functional-type(operands, $res)"
)]
pub struct SmfmacF3232x32x32Fp8Bf8Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    pub index: ValueId,
    #[attr(int = "i32")]
    pub cbsz: Attribute<'static>,
    #[attr(int = "i32")]
    pub abid: Attribute<'static>,
    pub res: Type<'static>,
}
