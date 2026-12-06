use super::*;

#[mlir::op(
    "gpu.create_dn_tensor",
    format = "async($asyncToken, $asyncDependencies) $memref `,` $dims attr-dict `:` type($dims) `into` type($memref)",
    traits(AttrSizedOperandSegments)
)]
pub struct CreateDnTensorOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    pub memref: ValueId,
    #[dtype(is = index)]
    pub dims: Vec<ValueId>,
    #[dtype(name = "dnTensor", is = "!gpu.sparse.dntensor_handle")]
    pub dn_tensor: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
