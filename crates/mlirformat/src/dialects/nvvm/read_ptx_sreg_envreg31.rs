use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg31",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg31Op {
    pub res: Type<'static>,
}
