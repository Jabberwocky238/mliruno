use super::*;

#[mlir::op(
    "llvm.intr.vector.insert",
    format = "$srcvec `,` $dstvec `[` $pos `]` attr-dict `:` type($srcvec) `into` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct vector_insert {
    #[slot(res)]
    pub dstvec: ValueId,
    #[slot(srcvec_ty)]
    pub srcvec: ValueId,
    #[attr(int = "i64")]
    pub pos: Attribute<'static>,
    pub srcvec_ty: Type<'static>,
    pub res: Type<'static>,
}
