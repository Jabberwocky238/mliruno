use super::*;

#[mlir::op(
    "gpu.destroy_dn_tensor",
    format = "async($asyncToken, $asyncDependencies) $dnTensor attr-dict",
    results(async_token)
)]
pub struct DestroyDnTensorOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(dn_tensor_ty, name = "dnTensor")]
    pub dn_tensor: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'static>,
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dn_tensor_ty: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
