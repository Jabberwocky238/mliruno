use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.vector.extract",
    format = "$srcvec `[` $pos `]` attr-dict `:` type($res) `from` type($srcvec)",
    traits(Pure, LLVM_AnyVector(srcvec), LLVM_AnyVector(res), I64Attr(pos))
)]
pub struct VectorExtractOp {
    pub srcvec: ValueId,
    #[attr(int = "i64")]
    pub pos: Attr,
    pub res: Ty,
}
