use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// 读缓冲区
#[mlir::op(
    "test.buffer_read",
    format = "$source attr-dict `:` type($source) `->` type($result)"
)]
pub struct BufferRead {
    pub source: ValueId,
    pub result: Ty,
}
