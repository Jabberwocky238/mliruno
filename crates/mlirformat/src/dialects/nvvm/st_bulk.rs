use super::*;

/// Bulk Store Op
#[mlir::op(
    "nvvm.st.bulk",
    format = "$addr `,` `size` `=` $size (`,` `init` `=` $initVal^)? attr-dict `:` type($addr)"
)]
pub struct BulkStoreOp {
    pub addr: ValueId,
    #[dtype(is = i64)]
    pub size: ValueId,
    #[name = "initVal"]
    #[attr(int = "i64", default = "0")]
    pub init_val: Option<Attribute<'static>>,
}
