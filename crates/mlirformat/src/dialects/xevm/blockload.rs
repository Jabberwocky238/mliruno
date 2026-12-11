use super::*;

/// subgroup block load
#[mlir::op(
    "xevm.blockload",
    format = "operands prop-dict attr-dict `:` functional-type(operands, results)"
)]
pub struct BlockLoadOp {
    pub ptr: ValueId,
    #[attr(dialect = "xevm.load_cache_control")]
    pub cache_control: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
