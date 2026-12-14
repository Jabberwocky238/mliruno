use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg12",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg12Op {
    pub res: Type<'static>,
}
