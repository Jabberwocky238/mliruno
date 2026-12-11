use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg29",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg29Op {
    pub res: Type<'static>,
}
