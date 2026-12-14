use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg14",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg14Op {
    pub res: Type<'static>,
}
