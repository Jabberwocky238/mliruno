use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.fadd", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultElementType)
)]
pub struct vector_reduce_fadd {
    #[slot(start_value_ty)]
    pub start_value: ValueId,
    #[slot(input_ty)]
    pub input: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'static>>,
    pub start_value_ty: Type<'static>,
    pub input_ty: Type<'static>,
    pub res: Type<'static>,
}
