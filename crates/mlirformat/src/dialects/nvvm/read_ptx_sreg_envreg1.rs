use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg1",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg1Op {
    pub res: Type<'static>,
}
