use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg3",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg3Op {
    pub res: Type<'static>,
}
