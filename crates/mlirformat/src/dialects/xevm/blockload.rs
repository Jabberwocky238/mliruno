use super::*;

/// subgroup block load
#[mlir::op(
    "xevm.blockload",
    format = "operands prop-dict attr-dict `:` functional-type(operands, results)",
    traits(LLVM_AnyPointer(ptr), AnyTypeOf<XeVM_1DBlockOperand>(res), BlockLoad(res), Reads(ptr))
)]
pub struct BlockLoadOp {
    pub ptr: ValueId,
    #[attr(dialect = "xevm.load_cache_control")]
    pub cache_control: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
