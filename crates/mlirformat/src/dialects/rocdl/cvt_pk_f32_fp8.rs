use super::*;

use mlircontext::Attr;

/// Convert packed fp8 to packed f32
#[mlir::op(
    "rocdl.cvt.pk.f32.fp8",
    format = "attr-dict $src `[` $wordSel `]` `:` type($res)",
    traits(Pure, I32(src), LLVM_Type(res), I1Attr(word_sel))
)]
pub struct CvtPkF32Fp8Op {
    #[dtype(is = i32)]
    pub src: ValueId,
    #[name = "wordSel"]
    #[attr(int = "i1")]
    pub word_sel: Attr,
    pub res: Ty,
}
