use super::*;

#[mlir::op(
    "llvm.fptosi",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct FPToSIOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
