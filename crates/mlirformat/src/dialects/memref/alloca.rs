use super::*;

use mlircontext::Attr;

#[mlir::op(
    "memref.alloca",
    format = "`(`$dynamicSizes`)` (`` `[` $symbolOperands^ `]`)? attr-dict `:` type($memref)",
    traits(DynamicSizes(dynamic_sizes, memref), AllocSymbols(symbol_operands, memref), AllocatesScoped(memref)),
    verify(AllocaScope())
)]
pub struct AllocaOp {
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

impl AllocaOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("alloca".into())]);
}
