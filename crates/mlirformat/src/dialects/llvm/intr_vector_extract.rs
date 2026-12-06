use super::*;

#[mlir::op(
    "llvm.intr.vector.extract",
    format = "$srcvec `[` $pos `]` attr-dict `:` type($res) `from` type($srcvec)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct vector_extract {
    #[slot(srcvec_ty)]
    pub srcvec: ValueId,
    #[attr(int = "i64")]
    pub pos: Attribute<'static>,
    pub srcvec_ty: Type<'static>,
    pub res: Type<'static>,
}
