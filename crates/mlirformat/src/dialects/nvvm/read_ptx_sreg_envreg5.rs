use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg5",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg5Op {
    pub res: Type<'static>,
}
