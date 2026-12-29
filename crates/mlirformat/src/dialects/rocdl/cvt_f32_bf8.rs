use super::*;

use mlircontext::Attr;

/// Convert bf8 to f32
#[mlir::op(
    "rocdl.cvt.f32.bf8",
    format = "attr-dict $srcA `[` $byteSel `]` `:` type($res)",
    traits(Pure, I32(src_a), LLVM_Type(res), I32Attr(byte_sel))
)]
pub struct CvtF32Bf8Op {
    #[name = "srcA"]
    #[dtype(is = i32)]
    pub src_a: ValueId,
    #[name = "byteSel"]
    #[attr(int = "i32")]
    pub byte_sel: Attr,
    pub res: Ty,
}
