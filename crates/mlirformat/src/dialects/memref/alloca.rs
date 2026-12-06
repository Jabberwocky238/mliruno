use super::*;

#[mlir::op(
    "memref.alloca",
    asm_name = "alloca",
    format = "`(`$dynamicSizes`)` (`` `[` $symbolOperands^ `]`)? attr-dict `:` type($memref)",
    results(memref),
    traits(AttrSizedOperandSegments)
)]
pub struct AllocaOp {
    #[slot(dynamic_sizes_ty, name = "dynamicSizes")]
    pub dynamic_sizes: Vec<ValueId>,
    #[slot(symbol_operands_ty, name = "symbolOperands")]
    pub symbol_operands: Vec<ValueId>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    #[dtype(is = index)]
    pub dynamic_sizes_ty: Type<'static>,
    #[dtype(is = index)]
    pub symbol_operands_ty: Type<'static>,
    pub memref: Type<'static>,
}
