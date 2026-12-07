//! vector 类型的视图（MLIR `VectorType`）。

use crate::{Dim, Shaped, ShapedKind, ShapedType, Type};

/// vector 类型的视图：`VectorType::try_from(&ty)` 相当于 MLIR 的 `dyn_cast<VectorType>`
#[derive(Debug, Clone, Copy)]
pub struct VectorType<'s, 'a> {
    shaped: &'s Shaped<'a>,
}

impl<'s, 'a> TryFrom<&'s Type<'a>> for VectorType<'s, 'a> {
    type Error = ();

    #[inline]
    fn try_from(t: &'s Type<'a>) -> Result<Self, ()> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::Vector => Ok(Self { shaped: s }),
            _ => Err(()),
        }
    }
}

impl<'s, 'a> ShapedType<'s, 'a> for VectorType<'s, 'a> {
    #[inline]
    fn shaped(&self) -> &'s Shaped<'a> {
        self.shaped
    }
}

impl VectorType<'_, '_> {
    /// 有可伸缩维（`vector<[4]xf32>`）
    #[inline]
    pub fn is_scalable(&self) -> bool {
        self.shape().is_some_and(|s| s.iter().any(|d| matches!(d, Dim::Scalable(_))))
    }

    /// 各维是否可伸缩
    #[inline]
    pub fn scalable_dims(&self) -> alloc::vec::Vec<bool> {
        self.shape().map_or_else(alloc::vec::Vec::new, |s| s.iter().map(|d| matches!(d, Dim::Scalable(_))).collect())
    }
}
