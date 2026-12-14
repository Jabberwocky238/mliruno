use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg17",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg17Op {
    pub res: Type<'static>,
}
