use mlircontext::Attr;

use crate::mlir;

/// 从 `gpu.binary` 的各个对象里选一个：按序号或按目标，不写为第一个
#[mlir::attr(
    "gpu.select_object",
    format = "(`<` $target^ `>`)?"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SelectObject {
    pub target: Option<Attr>,
}
