use super::*;

/// Convert two f32's to bf8
#[mlir::op(
    "rocdl.cvt.pk.bf8.f32",
    format = "attr-dict $srcA `,` $srcB `->` $old `[` $wordSel `]` `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, F32(src_a), F32(src_b), I32(old), LLVM_Type(res), I1Attr(word_sel))
)]
pub struct CvtPkBf8F32Op {
    #[name = "srcA"]
    #[dtype(is = f32)]
    pub src_a: ValueId,
    #[name = "srcB"]
    #[dtype(is = f32)]
    pub src_b: ValueId,
    #[dtype(is = i32)]
    pub old: ValueId,
    #[name = "wordSel"]
    #[attr(int = "i1")]
    pub word_sel: Attribute<'static>,
    pub res: Type<'static>,
}
