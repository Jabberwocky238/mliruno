use crate::mlir;

/// 上游 `NVVMMemorySpace`：`#nvvm.memory_space<generic>`
#[mlir::attr(
    "nvvm.memory_space",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum NVVMMemorySpace {
    generic,
    global,
    shared = 3,
    constant,
    local,
    tensor,
    shared_cluster,
}
