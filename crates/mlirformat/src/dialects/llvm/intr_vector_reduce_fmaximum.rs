use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.fmaximum",
    format = "`(` $in `)` attr-dict `:` functional-type($in, $res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultElementType)
)]
pub struct vector_reduce_fmaximum {
    #[slot(in_ty, name = "in")]
    pub in_: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'static>>,
    pub in_ty: Type<'static>,
    pub res: Type<'static>,
}
