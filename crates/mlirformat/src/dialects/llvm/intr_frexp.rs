use super::*;

#[mlir::op(
    "llvm.intr.frexp",
    format = "`(` $val `)` attr-dict `:` functional-type($val, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_ScalarOrVectorOf<LLVM_AnyFloat>(val), LLVM_Type(res))
)]
pub struct FractionExpOp {
    pub val: ValueId,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
