use super::*;

/// Convert f32 to fp8, stochiastic rounding
#[mlir::op(
    "rocdl.cvt.sr.fp8.f32",
    format = "attr-dict $srcA `,` $srcB `->` $old `[` $byteSel `]` `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, F32(src_a), I32(src_b), I32(old), LLVM_Type(res), I32Attr(byte_sel))
)]
pub struct CvtSrFp8F32Op {
    #[name = "srcA"]
    #[dtype(is = f32)]
    pub src_a: ValueId,
    #[name = "srcB"]
    #[dtype(is = i32)]
    pub src_b: ValueId,
    #[dtype(is = i32)]
    pub old: ValueId,
    #[name = "byteSel"]
    #[attr(int = "i32")]
    pub byte_sel: Attribute<'static>,
    pub res: Type<'static>,
}
