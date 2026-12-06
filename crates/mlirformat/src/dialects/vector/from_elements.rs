use super::*;

#[mlir::op(
    "vector.from_elements",
    format = "$elements attr-dict `:` type($dest)",
    results(dest),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct FromElementsOp {
    #[slot(elements_ty)]
    pub elements: Vec<ValueId>,
    #[dtype(el = dest)]
    pub elements_ty: Vec<Type<'static>>,
    pub dest: Type<'static>,
}
