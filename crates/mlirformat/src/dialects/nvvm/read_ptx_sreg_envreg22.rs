use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg22",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg22Op {
    pub res: Type<'static>,
}
