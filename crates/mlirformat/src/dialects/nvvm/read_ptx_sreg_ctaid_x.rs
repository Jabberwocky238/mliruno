use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.ctaid.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct BlockIdXOp {
    #[attr(dialect = "llvm.constant_range")]
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
