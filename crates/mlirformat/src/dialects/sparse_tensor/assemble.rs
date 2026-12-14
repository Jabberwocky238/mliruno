use super::*;

#[mlir::op(
    "sparse_tensor.assemble",
    format = "` ` `(` $levels `)` `,` $values attr-dict `:` `(` type($levels) `)` `,` type($values) `to` type($result)",
    traits(RankedTensorOf<AnySignlessIntegerOrIndex>(levels), RankedTensorOf<AnyType>(values), AnySparseTensor(result), Assemble(levels, values, result))
)]
pub struct AssembleOp {
    pub levels: Vec<ValueId>,
    pub values: ValueId,
    pub result: Type<'static>,
}
