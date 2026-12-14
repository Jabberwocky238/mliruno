use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg10",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EnvReg10Op {
    pub res: Type<'static>,
}
