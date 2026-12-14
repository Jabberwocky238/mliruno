use super::*;

/// Convert two F32 values to packed bf16x2.
#[mlir::op(
    "nvvm.convert.f32x2.to.bf16x2",
    format = "$src_hi `,` $src_lo (`,` $random_bits^)? attr-dict `:` type($dst)",
    traits(BoolAttr(relu), F32(src_hi, src_lo), I32(random_bits), VectorOfLengthAndType<2, BF16>(dst), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ConvertF32x2ToBf16x2(random_bits, rnd))
)]
pub struct ConvertF32x2ToBF16x2Op {
    #[dtype(is = f32)]
    pub src_hi: ValueId,
    #[dtype(is = f32)]
    pub src_lo: ValueId,
    #[dtype(is = i32)]
    pub random_bits: Option<ValueId>,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<NONE>")]
    pub rnd: Option<Attribute<'static>>,
    #[attr(dialect = "nvvm.sat_mode", default = "<NONE>")]
    pub sat: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'static>>,
    pub dst: Type<'static>,
}
