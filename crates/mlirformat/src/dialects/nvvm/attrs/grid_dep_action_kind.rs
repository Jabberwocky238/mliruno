use crate::mlir;

/// 上游 `GridDepActionKind`：`#nvvm<grid_dep_action wait>`
#[mlir::attr(
    "nvvm.grid_dep_action",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum GridDepActionKind {
    wait,
    launch_dependents,
}
