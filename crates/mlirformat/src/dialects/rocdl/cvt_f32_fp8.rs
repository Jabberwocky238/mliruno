use super::*;

/// Convert fp8 to f32
#[mlir::op(
    "rocdl.cvt.f32.fp8",
    format = "attr-dict $srcA `[` $byteSel `]` `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, I32(src_a), LLVM_Type(res), I32Attr(byte_sel))
)]
pub struct CvtF32Fp8Op {
    #[name = "srcA"]
    #[dtype(is = i32)]
    pub src_a: ValueId,
    #[name = "byteSel"]
    #[attr(int = "i32")]
    pub byte_sel: Attribute<'static>,
    pub res: Type<'static>,
}
