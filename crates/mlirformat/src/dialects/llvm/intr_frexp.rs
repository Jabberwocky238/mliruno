use super::*;

#[mlir::op(
    "llvm.intr.frexp",
    format = "`(` $val `)` attr-dict `:` functional-type($val, $res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct FractionExpOp {
    #[slot(val_ty)]
    pub val: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'static>>,
    pub val_ty: Type<'static>,
    pub res: Type<'static>,
}
