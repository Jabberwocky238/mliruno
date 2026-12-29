//! 由 scripts/verify/gen_nvvm_mma_tables.py 从上游 NVVMOps.td 的 `NVVM_MMA_OPS` 生成，勿手改。
//! 上游 `WMMALoadOp` / `WMMAStoreOp` / `WMMAMmaOp::getIntrinsicID` 非 0 的组合（layout 两种都有）。

use super::{MMAFrag, MMATypes};

/// wmma.load：(m, n, k, frag, eltype)
pub(crate) const WMMA_LOAD: [(i64, i64, i64, MMAFrag, MMATypes); 33] = [
    (8, 8, 4, MMAFrag::a, MMATypes::f64),
    (8, 8, 4, MMAFrag::b, MMATypes::f64),
    (8, 8, 4, MMAFrag::c, MMATypes::f64),
    (8, 32, 16, MMAFrag::a, MMATypes::f16),
    (8, 32, 16, MMAFrag::a, MMATypes::s8),
    (8, 32, 16, MMAFrag::a, MMATypes::u8),
    (8, 32, 16, MMAFrag::b, MMATypes::f16),
    (8, 32, 16, MMAFrag::b, MMATypes::s8),
    (8, 32, 16, MMAFrag::b, MMATypes::u8),
    (8, 32, 16, MMAFrag::c, MMATypes::f16),
    (8, 32, 16, MMAFrag::c, MMATypes::f32),
    (8, 32, 16, MMAFrag::c, MMATypes::s32),
    (16, 16, 8, MMAFrag::a, MMATypes::tf32),
    (16, 16, 8, MMAFrag::b, MMATypes::tf32),
    (16, 16, 8, MMAFrag::c, MMATypes::f32),
    (16, 16, 16, MMAFrag::a, MMATypes::f16),
    (16, 16, 16, MMAFrag::a, MMATypes::s8),
    (16, 16, 16, MMAFrag::a, MMATypes::u8),
    (16, 16, 16, MMAFrag::b, MMATypes::f16),
    (16, 16, 16, MMAFrag::b, MMATypes::s8),
    (16, 16, 16, MMAFrag::b, MMATypes::u8),
    (16, 16, 16, MMAFrag::c, MMATypes::f16),
    (16, 16, 16, MMAFrag::c, MMATypes::f32),
    (16, 16, 16, MMAFrag::c, MMATypes::s32),
    (32, 8, 16, MMAFrag::a, MMATypes::f16),
    (32, 8, 16, MMAFrag::a, MMATypes::s8),
    (32, 8, 16, MMAFrag::a, MMATypes::u8),
    (32, 8, 16, MMAFrag::b, MMATypes::f16),
    (32, 8, 16, MMAFrag::b, MMATypes::s8),
    (32, 8, 16, MMAFrag::b, MMATypes::u8),
    (32, 8, 16, MMAFrag::c, MMATypes::f16),
    (32, 8, 16, MMAFrag::c, MMATypes::f32),
    (32, 8, 16, MMAFrag::c, MMATypes::s32),
];

/// wmma.store：(m, n, k, frag, eltype)
pub(crate) const WMMA_STORE: [(i64, i64, i64, MMATypes); 11] = [
    (8, 8, 4, MMATypes::f64),
    (8, 32, 16, MMATypes::f16),
    (8, 32, 16, MMATypes::f32),
    (8, 32, 16, MMATypes::s32),
    (16, 16, 8, MMATypes::f32),
    (16, 16, 16, MMATypes::f16),
    (16, 16, 16, MMATypes::f32),
    (16, 16, 16, MMATypes::s32),
    (32, 8, 16, MMATypes::f16),
    (32, 8, 16, MMATypes::f32),
    (32, 8, 16, MMATypes::s32),
];

/// wmma.mma：(m, n, k, eltypeA, eltypeB)（eltypeB 是累加 / 结果的类型）
pub(crate) const WMMA_MMA: [(i64, i64, i64, MMATypes, MMATypes); 14] = [
    (8, 8, 4, MMATypes::f64, MMATypes::f64),
    (8, 32, 16, MMATypes::f16, MMATypes::f16),
    (8, 32, 16, MMATypes::f16, MMATypes::f32),
    (8, 32, 16, MMATypes::s8, MMATypes::s32),
    (8, 32, 16, MMATypes::u8, MMATypes::s32),
    (16, 16, 8, MMATypes::tf32, MMATypes::f32),
    (16, 16, 16, MMATypes::f16, MMATypes::f16),
    (16, 16, 16, MMATypes::f16, MMATypes::f32),
    (16, 16, 16, MMATypes::s8, MMATypes::s32),
    (16, 16, 16, MMATypes::u8, MMATypes::s32),
    (32, 8, 16, MMATypes::f16, MMATypes::f16),
    (32, 8, 16, MMATypes::f16, MMATypes::f32),
    (32, 8, 16, MMATypes::s8, MMATypes::s32),
    (32, 8, 16, MMATypes::u8, MMATypes::s32),
];
