use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.ctaid.z",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct BlockIdZOp {
    #[attr(dialect = "llvm.constant_range")]
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
