use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg30",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg30Op {
    pub res: Type<'static>,
}
