use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.vector.insert",
    format = "$srcvec `,` $dstvec `[` $pos `]` attr-dict `:` type($srcvec) `into` type($res)",
    traits(Pure, AllTypesMatch(dstvec, res), I64Attr(pos))
)]
pub struct VectorInsertOp {
    pub dstvec: ValueId,
    pub srcvec: ValueId,
    #[attr(int = "i64")]
    pub pos: Attr,
    pub res: Ty,
}
