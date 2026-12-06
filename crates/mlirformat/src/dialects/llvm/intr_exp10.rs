use super::*;

#[mlir::op(
    "llvm.intr.exp10",
    format = "`(` $in `)` attr-dict `:` functional-type($in, $res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct Exp10Op {
    #[slot(res, name = "in")]
    pub in_: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
