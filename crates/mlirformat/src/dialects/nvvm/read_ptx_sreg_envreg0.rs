use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg0",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg0Op {
    pub res: Type<'static>,
}
