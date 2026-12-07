use super::*;

#[mlir::op(
    "llvm.intr.fma",
    format = "`(` $a `,` $b `,` $c `)` attr-dict `:` functional-type($a $b $c, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct FMAOp {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
