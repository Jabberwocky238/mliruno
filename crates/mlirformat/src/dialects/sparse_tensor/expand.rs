use super::*;

#[mlir::op(
    "sparse_tensor.expand",
    format = "$tensor attr-dict `:` type($tensor) `to` type($values) `,` type($filled) `,` type($added)",
    traits(AnySparseTensor(tensor), StridedMemRefRankOf<AnyType, 1>(values), Strided1DMemRefOf<I1>(filled), Strided1DMemRefOf<Index>(added), Index(count))
)]
pub struct ExpandOp {
    pub tensor: ValueId,
    pub values: Ty,
    pub filled: Ty,
    pub added: Ty,
    #[dtype(is = index)]
    pub count: Ty,
}
