use super::*;

#[mlir::op(
    "memref.alloca",
    asm_name = "alloca",
    format = "`(`$dynamicSizes`)` (`` `[` $symbolOperands^ `]`)? attr-dict `:` type($memref)",
    traits(AttrSizedOperandSegments, AllocaScope(), DynamicSizes(dynamic_sizes, memref), AllocSymbols(symbol_operands, memref), AllocatesScoped(memref))
)]
pub struct AllocaOp {
    #[name = "dynamicSizes"]
    #[dtype(is = index)]
    pub dynamic_sizes: Vec<ValueId>,
    #[name = "symbolOperands"]
    #[dtype(is = index)]
    pub symbol_operands: Vec<ValueId>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    pub memref: Type<'static>,
}
