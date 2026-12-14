use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg25",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg25Op {
    pub res: Type<'static>,
}
