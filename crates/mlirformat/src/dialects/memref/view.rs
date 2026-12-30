use super::*;

#[mlir::op(
    "memref.view",
    format = "$source `[` $byte_shift `]` `` `[` $sizes `]` attr-dict `:` type($source) `to` qualified(type($result))",
    traits(Pure, View(source, sizes, result))
)]
pub struct ViewOp {
    pub source: ValueId,
    #[dtype(is = index)]
    pub byte_shift: ValueId,
    #[dtype(is = index)]
    pub sizes: Vec<ValueId>,
    pub result: Ty,
}

impl ViewOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("view".into())]);
}
