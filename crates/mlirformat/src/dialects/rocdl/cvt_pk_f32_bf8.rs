use super::*;

/// Convert packed bf8 to packed f32
#[mlir::op(
    "rocdl.cvt.pk.f32.bf8",
    format = "attr-dict $src `[` $wordSel `]` `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, I32(src), LLVM_Type(res), I1Attr(word_sel))
)]
pub struct CvtPkF32Bf8Op {
    #[dtype(is = i32)]
    pub src: ValueId,
    #[name = "wordSel"]
    #[attr(int = "i1")]
    pub word_sel: Attribute<'static>,
    pub res: Type<'static>,
}
