use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg4",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg4Op {
    pub res: Type<'static>,
}
