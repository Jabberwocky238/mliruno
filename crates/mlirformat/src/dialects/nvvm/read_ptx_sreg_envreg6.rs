use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg6",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg6Op {
    pub res: Type<'static>,
}
