use crate::mlir;

/// 上游 `SetMaxRegisterAction`：`#nvvm<action decrease>`
#[mlir::attr(
    "nvvm.action",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum SetMaxRegisterAction {
    decrease = 1,
    increase = 0,
}
