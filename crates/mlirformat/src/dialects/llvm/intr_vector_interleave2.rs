use super::*;

#[mlir::op(
    "llvm.intr.vector.interleave2",
    traits(Pure, AllTypesMatch(vec1, vec2))
)]
pub struct VectorInterleave2Op {
    pub vec1: ValueId,
    pub vec2: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VectorInterleave2Op {}

impl crate::IRPrint for VectorInterleave2Op {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
