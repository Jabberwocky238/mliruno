use super::*;

#[mlir::op(
    "gpu.create_csc",
    format = "async($asyncToken, $asyncDependencies) $rows `,` $cols `,` $nnz `,` $colPos `,` $rowIdxs `,` $values attr-dict `:` type($colPos) `,` type($rowIdxs) `,` type($values)",
    results(
        spmat,
        async_token
    )
)]
pub struct CreateCscOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(rows_ty)]
    pub rows: ValueId,
    #[slot(cols_ty)]
    pub cols: ValueId,
    #[slot(nnz_ty)]
    pub nnz: ValueId,
    #[slot(col_pos_ty, name = "colPos")]
    pub col_pos: ValueId,
    #[slot(row_idxs_ty, name = "rowIdxs")]
    pub row_idxs: ValueId,
    #[slot(values_ty)]
    pub values: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'static>,
    #[dtype(is = index)]
    pub rows_ty: Type<'static>,
    #[dtype(is = index)]
    pub cols_ty: Type<'static>,
    #[dtype(is = index)]
    pub nnz_ty: Type<'static>,
    pub col_pos_ty: Type<'static>,
    pub row_idxs_ty: Type<'static>,
    pub values_ty: Type<'static>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
