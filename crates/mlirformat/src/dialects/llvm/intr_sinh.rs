use super::*;

#[mlir::op(
    "llvm.intr.sinh",
    format = "`(` $in `)` attr-dict `:` functional-type($in, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct SinhOp {
    #[name = "in"]
    pub in_: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
