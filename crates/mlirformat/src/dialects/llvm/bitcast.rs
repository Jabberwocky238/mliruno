use super::*;

#[mlir::op(
    "llvm.bitcast",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<LLVM_AnyNonAggregate>(arg), AnyTypeOf<LLVM_AnyNonAggregate>(res), Bitcast(arg, res))
)]
pub struct BitcastOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
