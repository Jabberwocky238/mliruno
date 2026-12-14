use super::*;

#[mlir::op(
    "llvm.intr.vector.extract",
    format = "$srcvec `[` $pos `]` attr-dict `:` type($res) `from` type($srcvec)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_AnyVector(srcvec), LLVM_AnyVector(res), I64Attr(pos))
)]
pub struct VectorExtractOp {
    pub srcvec: ValueId,
    #[attr(int = "i64")]
    pub pos: Attribute<'static>,
    pub res: Type<'static>,
}
