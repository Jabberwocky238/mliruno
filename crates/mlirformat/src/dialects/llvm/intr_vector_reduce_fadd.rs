use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.vector.reduce.fadd",
    traits(Pure, SameOperandsAndResultElementType)
)]
pub struct VectorReduceFAddOp {
    pub start_value: ValueId,
    pub input: ValueId,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attr>,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VectorReduceFAddOp {}

impl crate::IRPrint for VectorReduceFAddOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
