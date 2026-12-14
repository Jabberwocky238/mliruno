use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg23",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg23Op {
    pub res: Type<'static>,
}
