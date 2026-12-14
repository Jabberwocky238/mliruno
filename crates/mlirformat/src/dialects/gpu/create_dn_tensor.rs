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
    #[name = "dnTensor"]
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dn_tensor: Type<'static>,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Option<Type<'static>>,
}
