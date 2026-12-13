use super::*;

#[mlir::op(
    "sparse_tensor.assemble",
    format = "` ` `(` $levels `)` `,` $values attr-dict `:` `(` type($levels) `)` `,` type($values) `to` type($result)",
)]
pub struct AssembleOp {
    pub levels: Vec<ValueId>,
    pub values: ValueId,
    pub result: Type<'static>,
}
