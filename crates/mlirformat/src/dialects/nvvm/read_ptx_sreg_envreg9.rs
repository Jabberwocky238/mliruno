use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg9",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg9Op {
    pub res: Type<'static>,
}
