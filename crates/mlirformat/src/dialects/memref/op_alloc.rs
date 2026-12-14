use super::*;

#[mlir::op(
    "memref.alloc",
    asm_name = "alloc",
    format = "`(`$dynamicSizes`)` (`` `[` $symbolOperands^ `]`)? attr-dict `:` type($memref)",
    traits(AttrSizedOperandSegments, DynamicSizes(dynamic_sizes, memref), AllocSymbols(symbol_operands, memref), Allocates(memref))
)]
pub struct AllocOp {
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
