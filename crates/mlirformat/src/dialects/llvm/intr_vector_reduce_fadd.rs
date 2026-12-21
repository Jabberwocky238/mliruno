use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.fadd",
    generic_only,
    traits(Pure, SameOperandsAndResultElementType)
)]
pub struct VectorReduceFAddOp {
    pub start_value: ValueId,
    pub input: ValueId,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'static>>,
    pub res: Ty,
}
