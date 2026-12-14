use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg11",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg11Op {
    pub res: Type<'static>,
}
