use mlircontext::ValueId;
use mlirformat::mlir;

/// 写缓冲区
#[mlir::op(
    "test.buffer_write",
    format = "$value `,` $dest attr-dict `:` type($dest)"
)]
pub struct BufferWrite {
    pub value: ValueId,
    pub dest: ValueId,
}
