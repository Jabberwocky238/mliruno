use super::*;

#[mlir::op(
    "gpu.create_coo",
    format = "async($asyncToken, $asyncDependencies) $rows `,` $cols `,` $nnz `,` $rowIdxs `,` $colIdxs `,` $values attr-dict `:` type($rowIdxs) `,` type($colIdxs) `,` type($values)",
    results(
        spmat,
        async_token
    )
)]
pub struct CreateCooOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(rows_ty)]
    pub rows: ValueId,
    #[slot(cols_ty)]
    pub cols: ValueId,
    #[slot(nnz_ty)]
    pub nnz: ValueId,
    #[slot(row_idxs_ty, name = "rowIdxs")]
    pub row_idxs: ValueId,
    #[slot(col_idxs_ty, name = "colIdxs")]
    pub col_idxs: ValueId,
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
    pub row_idxs_ty: Type<'static>,
    pub col_idxs_ty: Type<'static>,
    pub values_ty: Type<'static>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
