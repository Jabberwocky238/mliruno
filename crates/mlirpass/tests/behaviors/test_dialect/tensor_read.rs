use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// 读张量（行为"可缓冲化"由测试登记：缓冲化成 test.buffer_read）
#[mlir::op(
    "test.tensor_read",
    format = "$source attr-dict `:` type($source) `->` type($result)",
    traits(NoMemoryEffect)
)]
pub struct TensorRead {
    pub source: ValueId,
    pub result: Ty,
}
