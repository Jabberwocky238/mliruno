use super::*;

#[mlir::op(
    "llvm.intr.ldexp",
    format = "`(` $val `,` $power `)` attr-dict `:` functional-type($val $power, $res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct LoadExpOp {
    #[slot(val_ty)]
    pub val: ValueId,
    #[slot(power_ty)]
    pub power: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'static>>,
    pub val_ty: Type<'static>,
    pub power_ty: Type<'static>,
    pub res: Type<'static>,
}
