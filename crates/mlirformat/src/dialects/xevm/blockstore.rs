use super::*;

/// subgroup block store
#[mlir::op(
    "xevm.blockstore",
    format = "operands prop-dict attr-dict `:` `(` type(operands) `)`"
)]
pub struct BlockStoreOp {
    pub ptr: ValueId,
    pub val: ValueId,
    #[attr(dialect = "xevm.store_cache_control")]
    pub cache_control: Option<Attribute<'static>>,
}
