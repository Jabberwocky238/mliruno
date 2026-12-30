use super::*;

#[mlir::op(
    "tensor.insert",
    format = "$scalar `into` $dest `[` $indices `]` attr-dict `:` type($dest)",
    traits(Pure, AllTypesMatch(dest, result), InsertIndices(dest, indices))
)]
pub struct InsertOp {
    #[dtype(map(result, crate::Shaped::elem_of))]
    pub scalar: ValueId,
    pub dest: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub result: Ty,
}

impl InsertOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("inserted".into())]);
}
