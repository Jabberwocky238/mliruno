use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg15",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg15Op {
    pub res: Type<'static>,
}
