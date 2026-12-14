use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg7",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg7Op {
    pub res: Type<'static>,
}
