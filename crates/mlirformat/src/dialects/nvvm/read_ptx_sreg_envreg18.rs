use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg18",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg18Op {
    pub res: Type<'static>,
}
