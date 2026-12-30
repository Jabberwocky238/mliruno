use super::*;

#[mlir::op(
    "tensor.from_elements",
    format = "$elements attr-dict `:` type($result)",
    traits(Pure, FromElementsTypes(elements, result), AnyType(elements), AnyStaticShapeTensor(result))
)]
pub struct FromElementsOp {
    #[dtype(map(result, crate::Shaped::elem_of))]
    pub elements: Vec<ValueId>,
    pub result: Ty,
}

impl FromElementsOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("from_elements".into())]);
}
