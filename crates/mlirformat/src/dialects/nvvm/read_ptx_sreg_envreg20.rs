use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg20",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg20Op {
    pub res: Type<'static>,
}
