use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg27",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg27Op {
    pub res: Type<'static>,
}
