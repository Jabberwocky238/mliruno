use super::*;

#[mlir::op(
    "llvm.comdat",
    format = "$sym_name $body attr-dict",
    traits(NoRegionArguments, NoTerminator, SymbolTable)
)]
pub struct ComdatOp {
    #[attr(symbol)]
    pub sym_name: Attribute<'static>,
    pub body: RegionId,
}
