//! 代码放进哪一段

/// 代码放进哪一段（分段同 HotSpot：短命、换得勤的与长命的分开，减少碎片）；桩与跳板另有一段，由缓存自己管
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeTier {
    /// 基线代码（O0 + Fastalloc，SPEC 8.5.1 阶段 2 的基线层）
    Baseline,
    /// 优化代码
    Optimized,
}
