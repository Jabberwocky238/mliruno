use super::*;

#[mlir::op(
    "gpu.create_csr",
    format = "async($asyncToken, $asyncDependencies) $rows `,` $cols `,` $nnz `,` $rowPos `,` $colIdxs `,` $values attr-dict `:` type($rowPos) `,` type($colIdxs) `,` type($values)",
)]
pub struct CreateCsrOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = index)]
    pub rows: ValueId,
    #[dtype(is = index)]
    pub cols: ValueId,
    #[dtype(is = index)]
    pub nnz: ValueId,
    #[name = "rowPos"]
    pub row_pos: ValueId,
    #[name = "colIdxs"]
    pub col_idxs: ValueId,
    pub values: ValueId,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat: Type<'static>,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
