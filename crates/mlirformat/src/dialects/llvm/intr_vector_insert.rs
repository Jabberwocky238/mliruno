use super::*;

#[mlir::op(
    "llvm.intr.vector.insert",
    format = "$srcvec `,` $dstvec `[` $pos `]` attr-dict `:` type($srcvec) `into` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, AllTypesMatch(dstvec, res), NoMemoryEffect, I64Attr(pos))
)]
pub struct VectorInsertOp {
    pub dstvec: ValueId,
    pub srcvec: ValueId,
    #[attr(int = "i64")]
    pub pos: Attribute<'static>,
    pub res: Type<'static>,
}
