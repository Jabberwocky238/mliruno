use crate::mlir;

/// 上游 `MemorySpace`：`#xegpu<memory_space global>`
#[mlir::attr(
    "xegpu.memory_space",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MemorySpace {
    global,
    slm = 3,
}
