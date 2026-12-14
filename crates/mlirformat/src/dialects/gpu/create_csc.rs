use super::*;

#[mlir::op(
    "gpu.create_csc",
    format = "async($asyncToken, $asyncDependencies) $rows `,` $cols `,` $nnz `,` $colPos `,` $rowIdxs `,` $values attr-dict `:` type($colPos) `,` type($rowIdxs) `,` type($values)",
    traits(AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token), Index(rows, cols, nnz), AnyMemRef(col_pos, row_idxs, values), AnyTypeOf<GPU_SparseSpMatHandle>(spmat))
)]
pub struct CreateCscOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = index)]
    pub rows: ValueId,
    #[dtype(is = index)]
    pub cols: ValueId,
    #[dtype(is = index)]
    pub nnz: ValueId,
    #[name = "colPos"]
    pub col_pos: ValueId,
    #[name = "rowIdxs"]
    pub row_idxs: ValueId,
    pub values: ValueId,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat: Type<'static>,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Option<Type<'static>>,
}
