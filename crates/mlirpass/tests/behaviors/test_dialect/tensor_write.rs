use mlircontext::{Ty, ValueId};
use mlirformat::mlir;

/// 原地写张量，结果与 `dest` 同一块缓冲区（行为"可缓冲化"由测试登记：缓冲化成 test.buffer_write）
#[mlir::op(
    "test.tensor_write",
    format = "$value `,` $dest attr-dict `:` type($dest) `->` type($result)",
    traits(NoMemoryEffect)
)]
pub struct TensorWrite {
    pub value: ValueId,
    pub dest: ValueId,
    pub result: Ty,
}
