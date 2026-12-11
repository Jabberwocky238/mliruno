use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg6",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg6Op {
    pub res: Type<'static>,
}
