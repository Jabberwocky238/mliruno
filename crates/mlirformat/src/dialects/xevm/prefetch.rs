use super::*;

/// Prefetch data into a cache subsystem.
#[mlir::op(
    "xevm.prefetch",
    format = "operands prop-dict attr-dict `:` `(` type(operands) `)`",
    traits(LLVM_AnyPointer(ptr))
)]
pub struct PrefetchOp {
    pub ptr: ValueId,
    #[attr(dialect = "xevm.load_cache_control")]
    pub cache_control: Option<Attribute<'static>>,
}
