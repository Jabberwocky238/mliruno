use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg8",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg8Op {
    pub res: Type<'static>,
}
