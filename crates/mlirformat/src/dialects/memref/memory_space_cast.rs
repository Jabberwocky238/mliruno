use super::*;

#[mlir::op(
    "memref.memory_space_cast",
    asm_name = "memspacecast",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
    traits(Pure, SameOperandsAndResultElementType, SameOperandsAndResultShape)
)]
pub struct MemorySpaceCastOp {
    pub source: ValueId,
    pub dest: Ty,
}
