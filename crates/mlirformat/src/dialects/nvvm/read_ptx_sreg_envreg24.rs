use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg24",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg24Op {
    pub res: Type<'static>,
}
