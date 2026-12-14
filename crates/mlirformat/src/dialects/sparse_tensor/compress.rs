use super::*;

#[mlir::op(
    "sparse_tensor.compress",
    format = "$values `,` $filled `,` $added `,` $count `into` $tensor `[` $lvlCoords `]` attr-dict `:` type($values) `,` type($filled) `,` type($added) `,` type($tensor)",
    traits(StridedMemRefRankOf<AnyType, 1>(values), Strided1DMemRefOf<I1>(filled), Strided1DMemRefOf<Index>(added), Index(count), AnySparseTensor(tensor), Index(lvl_coords), AnySparseTensor(result), AllTypesMatch(tensor, result), Compress(tensor, lvl_coords))
)]
pub struct CompressOp {
    pub values: ValueId,
    pub filled: ValueId,
    pub added: ValueId,
    #[dtype(is = index)]
    pub count: ValueId,
    pub tensor: ValueId,
    #[name = "lvlCoords"]
    #[dtype(is = index)]
    pub lvl_coords: Vec<ValueId>,
    #[dtype(eq = tensor)]
    pub result: Type<'static>,
}
