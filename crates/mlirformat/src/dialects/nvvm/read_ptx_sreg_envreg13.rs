use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg13",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg13Op {
    pub res: Type<'static>,
}
