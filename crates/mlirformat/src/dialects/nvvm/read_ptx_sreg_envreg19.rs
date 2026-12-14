use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg19",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg19Op {
    pub res: Type<'static>,
}
