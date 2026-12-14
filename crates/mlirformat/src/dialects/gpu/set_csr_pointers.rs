use super::*;

#[mlir::op(
    "gpu.set_csr_pointers",
    format = "async($asyncToken, $asyncDependencies) $spmat `,` $positions `,` $coordinates `,` $values attr-dict `:` type($positions) `,` type($coordinates) `,` type($values)",
    traits(AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token), AnyTypeOf<GPU_SparseSpMatHandle>(spmat), AnyMemRef(positions, coordinates, values))
)]
pub struct SetCsrPointersOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat: ValueId,
    pub positions: ValueId,
    pub coordinates: ValueId,
    pub values: ValueId,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Option<Type<'static>>,
}
