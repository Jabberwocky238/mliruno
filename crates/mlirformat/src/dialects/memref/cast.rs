use super::*;

#[mlir::op(
    "memref.cast",
    asm_name = "cast",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
    traits(Pure, SameOperandsAndResultShape, MemrefCastCompatible(source, dest))
)]
pub struct CastOp {
    pub source: ValueId,
    pub dest: Ty,
}
