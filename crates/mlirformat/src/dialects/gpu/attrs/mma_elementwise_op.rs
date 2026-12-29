use crate::mlir;

/// 协作矩阵逐元素的运算
#[mlir::attr(
    "gpu.mma_element_wise",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MMAElementwiseOp {
    addf,
    mulf,
    subf,
    maxf,
    minf,
    divf,
    addi,
    muli,
    subi,
    divs,
    divu,
    negatef,
    negates,
    extf,
    truncf,
}
