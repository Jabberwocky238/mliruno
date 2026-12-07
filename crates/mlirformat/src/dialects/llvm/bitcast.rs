use super::*;

#[mlir::op(
    "llvm.bitcast",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct BitcastOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
