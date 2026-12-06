use super::*;

#[mlir::op(
    "tensor.from_elements",
    asm_name = "from_elements",
    format = "$elements attr-dict `:` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct FromElementsOp {
    #[slot(elements_ty)]
    pub elements: Vec<ValueId>,
    #[dtype(el = result)]
    pub elements_ty: Vec<Type<'static>>,
    pub result: Type<'static>,
}
