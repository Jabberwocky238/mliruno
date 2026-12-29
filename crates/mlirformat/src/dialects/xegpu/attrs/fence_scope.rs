use crate::mlir;

/// 上游 `FenceScope`：`#xegpu<fence_scope workgroup>`
#[mlir::attr(
    "xegpu.fence_scope",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum FenceScope {
    workgroup,
    gpu,
}
