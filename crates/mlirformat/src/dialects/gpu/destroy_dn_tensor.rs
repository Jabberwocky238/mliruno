use super::*;

#[mlir::op(
    "gpu.destroy_dn_tensor",
    format = "async($asyncToken, $asyncDependencies) $dnTensor attr-dict",
    traits(AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token), AnyTypeOf<GPU_SparseDnTensorHandle>(dn_tensor))
)]
pub struct DestroyDnTensorOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[name = "dnTensor"]
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dn_tensor: ValueId,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Option<Type<'static>>,
}
