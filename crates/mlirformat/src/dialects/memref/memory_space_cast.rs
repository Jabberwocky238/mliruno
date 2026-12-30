use super::*;

#[mlir::op(
    "memref.memory_space_cast",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
    traits(Pure, SameOperandsAndResultElementType, SameOperandsAndResultShape)
)]
pub struct MemorySpaceCastOp {
    pub source: ValueId,
    pub dest: Ty,
}

impl MemorySpaceCastOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("memspacecast".into())]);
}
