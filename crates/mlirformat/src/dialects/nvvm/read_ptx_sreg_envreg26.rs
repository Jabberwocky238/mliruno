use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg26",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg26Op {
    pub res: Type<'static>,
}
