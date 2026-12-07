use super::*;

#[mlir::op(
    "llvm.intr.ldexp",
    format = "`(` $val `,` $power `)` attr-dict `:` functional-type($val $power, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct LoadExpOp {
    pub val: ValueId,
    pub power: ValueId,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
