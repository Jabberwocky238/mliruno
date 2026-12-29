use super::*;

use mlircontext::Attr;

/// Prefetch data into a cache subsystem.
#[mlir::op(
    "xevm.prefetch",
    format = "operands prop-dict attr-dict `:` `(` type(operands) `)`",
    traits(AnyTypeOf<(LLVM_PointerInAddressSpace<1>, LLVM_PointerInAddressSpace<4>)>(ptr))
)]
pub struct PrefetchOp {
    pub ptr: ValueId,
    #[attr(dialect = "xevm.load_cache_control")]
    pub cache_control: Option<Attr>,
}
