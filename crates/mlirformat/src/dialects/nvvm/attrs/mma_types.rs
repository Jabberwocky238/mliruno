use crate::mlir;

/// 上游 `MMATypes`：`#nvvm.mma_type<f16>`
#[mlir::attr(
    "nvvm.mma_type",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MMATypes {
    f16,
    f32,
    tf32,
    bf16 = 9,
    s8 = 4,
    u8 = 3,
    s32 = 5,
    s4 = 8,
    u4 = 7,
    b1 = 6,
    f64 = 10,
    e4m3,
    e5m2,
    e3m2,
    e2m3,
    e2m1,
}
