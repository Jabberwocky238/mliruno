use super::*;

#[mlir::op(
    "gpu.create_coo_aos",
    format = "async($asyncToken, $asyncDependencies) $rows `,` $cols `,` $nnz `,` $idxs `,` $values attr-dict `:` type($idxs) `,` type($values)",
    traits(AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token), Index(rows, cols, nnz), AnyMemRef(idxs, values), AnyTypeOf<GPU_SparseSpMatHandle>(spmat))
)]
pub struct CreateCooAoSOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = index)]
    pub rows: ValueId,
    #[dtype(is = index)]
    pub cols: ValueId,
    #[dtype(is = index)]
    pub nnz: ValueId,
    pub idxs: ValueId,
    pub values: ValueId,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat: Type<'static>,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Option<Type<'static>>,
}
