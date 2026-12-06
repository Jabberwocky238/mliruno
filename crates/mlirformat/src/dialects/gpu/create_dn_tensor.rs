use super::*;

#[mlir::op(
    "gpu.create_dn_tensor",
    format = "async($asyncToken, $asyncDependencies) $memref `,` $dims attr-dict `:` type($dims) `into` type($memref)",
    results(
        dn_tensor,
        async_token
    ),
    traits(AttrSizedOperandSegments)
)]
pub struct CreateDnTensorOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(dims_ty)]
    pub dims: Vec<ValueId>,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'static>,
    pub memref_ty: Type<'static>,
    #[dtype(is = index)]
    pub dims_ty: Type<'static>,
    #[dtype(name = "dnTensor", is = "!gpu.sparse.dntensor_handle")]
    pub dn_tensor: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
