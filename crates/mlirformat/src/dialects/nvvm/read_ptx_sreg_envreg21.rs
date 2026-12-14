use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg21",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg21Op {
    pub res: Type<'static>,
}
