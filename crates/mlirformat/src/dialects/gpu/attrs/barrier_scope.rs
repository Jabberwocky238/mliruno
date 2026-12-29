use crate::mlir;

/// 屏障的作用域
#[mlir::attr(
    "gpu.barrier_scope",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum BarrierScope {
    subgroup = 1,
    workgroup,
    cluster,
}
