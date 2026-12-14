use super::*;

/// Convert packed fp8 to packed f32
#[mlir::op(
    "rocdl.cvt.pk.f32.fp8",
    format = "attr-dict $src `[` $wordSel `]` `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, I32(src), LLVM_Type(res), I1Attr(word_sel))
)]
pub struct CvtPkF32Fp8Op {
    #[dtype(is = i32)]
    pub src: ValueId,
    #[name = "wordSel"]
    #[attr(int = "i1")]
    pub word_sel: Attribute<'static>,
    pub res: Type<'static>,
}
