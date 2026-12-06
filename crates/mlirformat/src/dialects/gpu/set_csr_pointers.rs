use super::*;

#[mlir::op(
    "gpu.set_csr_pointers",
    format = "async($asyncToken, $asyncDependencies) $spmat `,` $positions `,` $coordinates `,` $values attr-dict `:` type($positions) `,` type($coordinates) `,` type($values)",
    results(async_token)
)]
pub struct SetCsrPointersOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(spmat_ty)]
    pub spmat: ValueId,
    #[slot(positions_ty)]
    pub positions: ValueId,
    #[slot(coordinates_ty)]
    pub coordinates: ValueId,
    #[slot(values_ty)]
    pub values: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'static>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_ty: Type<'static>,
    pub positions_ty: Type<'static>,
    pub coordinates_ty: Type<'static>,
    pub values_ty: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
