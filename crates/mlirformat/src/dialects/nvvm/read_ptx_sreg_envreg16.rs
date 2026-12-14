use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg16",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg16Op {
    pub res: Type<'static>,
}
