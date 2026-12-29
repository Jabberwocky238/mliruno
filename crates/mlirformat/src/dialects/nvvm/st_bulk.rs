use super::*;

use mlircontext::Attr;

/// Bulk Store Op
#[mlir::op(
    "nvvm.st.bulk",
    format = "$addr `,` `size` `=` $size (`,` `init` `=` $initVal^)? attr-dict `:` type($addr)",
    traits(I64Attr(init_val), AnyTypeOf<(LLVM_PointerInAddressSpace<0>, LLVM_PointerInAddressSpace<3>)>(addr), I64(size), BulkStore(init_val))
)]
pub struct BulkStoreOp {
    pub addr: ValueId,
    #[dtype(is = i64)]
    pub size: ValueId,
    #[name = "initVal"]
    #[attr(int = "i64", default = "0")]
    pub init_val: Option<Attr>,
}
