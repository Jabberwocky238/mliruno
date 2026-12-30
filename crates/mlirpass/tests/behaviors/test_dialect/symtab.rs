use mlircontext::RegionId;
use mlirformat::mlir;

/// trait 位 `SymbolTable`：region 里是一张符号表
#[mlir::op(
    "test.symtab",
    format = "$region attr-dict",
    traits(NoTerminator, SingleBlock, SymbolTable)
)]
pub struct SymTab {
    pub region: RegionId,
}
