use super::*;

use crate::dialects::llvm::LlvmStruct;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.permlane32.swap",
    format = "attr-dict $old `,` $src `,` $fi `,` $boundControl `:` `(` type($old) `,` type($src) `)` `->` type($res)",
    traits(I32(old), I32(src), AnyTypeOf<ROCDL_I32PairStruct>(res), I1Attr(fi), I1Attr(bound_control))
)]
pub struct Permlane32SwapOp {
    pub old: ValueId,
    pub src: ValueId,
    #[attr(int = "i1")]
    pub fi: Attr,
    #[name = "boundControl"]
    #[attr(int = "i1")]
    pub bound_control: Attr,
    #[dtype(stripped = LlvmStruct)]
    pub res: Ty,
}
