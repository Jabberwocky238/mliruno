use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg2",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg2Op {
    pub res: Type<'static>,
}
