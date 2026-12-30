use super::*;

#[mlir::op(
    "tensor.dim",
    format = "attr-dict $source `,` $index `:` type($source)",
    traits(NoMemoryEffect, AnyNon0RankedOrUnrankedTensor(source), Index(index, result))
)]
pub struct DimOp {
    pub source: ValueId,
    #[dtype(is = index)]
    pub index: ValueId,
    #[dtype(is = index)]
    pub result: Ty,
}

impl DimOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("dim".into())]);
}
