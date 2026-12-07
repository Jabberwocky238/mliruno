//! 有形状类型视图的共有查询（MLIR `ShapedType`）。

use crate::{Dim, Shaped, Type};

/// [`MemRefType`](crate::MemRefType)、[`VectorType`](crate::VectorType)、[`TensorType`](crate::TensorType) 共有的查询
pub trait ShapedType<'s, 'a: 's> {
    /// 视图借用的 `Shaped`
    fn shaped(&self) -> &'s Shaped<'a>;

    /// 各维（无秩时为 `None`）
    #[inline]
    fn shape(&self) -> Option<&'s [Dim]> {
        self.shaped().shape.as_deref()
    }

    /// 各维的长度（动态维为 `i64::MIN`，同 [`Shaped::dims`]；无秩时为 `None`）
    #[inline]
    fn dims(&self) -> Option<alloc::vec::Vec<i64>> {
        self.shaped().dims()
    }

    /// 秩（无秩时为 `None`）
    #[inline]
    fn rank(&self) -> Option<usize> {
        self.shape().map(<[Dim]>::len)
    }

    /// 有秩
    #[inline]
    fn has_rank(&self) -> bool {
        self.shape().is_some()
    }

    /// 各维都是静态的（有秩且没有动态维）
    #[inline]
    fn has_static_shape(&self) -> bool {
        self.shape().is_some_and(|s| !s.iter().any(|d| matches!(d, Dim::Dynamic)))
    }

    /// 元素类型
    #[inline]
    fn elem(&self) -> &'s Type<'a> {
        &self.shaped().elem
    }
}
