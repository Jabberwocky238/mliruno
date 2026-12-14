use super::*;

#[mlir::op(
    "gpu.create_coo",
    format = "async($asyncToken, $asyncDependencies) $rows `,` $cols `,` $nnz `,` $rowIdxs `,` $colIdxs `,` $values attr-dict `:` type($rowIdxs) `,` type($colIdxs) `,` type($values)",
    traits(AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token), Index(rows, cols, nnz), AnyMemRef(row_idxs, col_idxs, values), AnyTypeOf<GPU_SparseSpMatHandle>(spmat))
)]
pub struct CreateCooOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = index)]
    pub rows: ValueId,
    #[dtype(is = index)]
    pub cols: ValueId,
    #[dtype(is = index)]
    pub nnz: ValueId,
    #[name = "rowIdxs"]
    pub row_idxs: ValueId,
    #[name = "colIdxs"]
    pub col_idxs: ValueId,
    pub values: ValueId,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat: Type<'static>,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Option<Type<'static>>,
}
