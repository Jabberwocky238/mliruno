use super::*;

#[mlir::op(
    "tensor.from_elements",
    asm_name = "from_elements",
    format = "$elements attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct FromElementsOp {
    #[dtype(el = result)]
    pub elements: Vec<ValueId>,
    pub result: Type<'static>,
}
