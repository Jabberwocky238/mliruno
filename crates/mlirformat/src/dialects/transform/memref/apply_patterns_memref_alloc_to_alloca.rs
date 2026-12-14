use super::*;

#[mlir::op(
    "transform.apply_patterns.memref.alloc_to_alloca",
    format = "(`size_limit` `(` $size_limit^ `)`)? attr-dict",
    traits(I64Attr(size_limit))
)]
pub struct ApplyAllocToAllocaOp {
    #[attr(int = "i64")]
    pub size_limit: Option<Attribute<'static>>,
}
