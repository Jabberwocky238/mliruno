use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg28",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg28Op {
    pub res: Type<'static>,
}
