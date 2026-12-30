use super::*;

use mlircontext::Attr;

#[mlir::op(
    "memref.alloc",
    format = "`(`$dynamicSizes`)` (`` `[` $symbolOperands^ `]`)? attr-dict `:` type($memref)",
    traits(DynamicSizes(dynamic_sizes, memref), AllocSymbols(symbol_operands, memref), Allocates(memref))
)]
pub struct AllocOp {
    #[name = "dynamicSizes"]
    #[dtype(is = index)]
    pub dynamic_sizes: Vec<ValueId>,
    #[name = "symbolOperands"]
    #[dtype(is = index)]
    pub symbol_operands: Vec<ValueId>,
    #[attr(int = "i64")]
    pub alignment: Option<Attr>,
    pub memref: Ty,
}

impl AllocOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("alloc".into())]);
}
