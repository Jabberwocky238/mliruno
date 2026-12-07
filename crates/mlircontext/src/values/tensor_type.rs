//! tensor 类型的视图（MLIR `TensorType`）。

use crate::{Attribute, Shaped, ShapedKind, ShapedType, Type};

/// tensor 类型的视图：`TensorType::try_from(&ty)` 相当于 MLIR 的 `dyn_cast<TensorType>`（有秩、无秩都算）
#[derive(Debug, Clone, Copy)]
pub struct TensorType<'s, 'a> {
    shaped: &'s Shaped<'a>,
}

impl<'s, 'a> TryFrom<&'s Type<'a>> for TensorType<'s, 'a> {
    type Error = ();

    #[inline]
    fn try_from(t: &'s Type<'a>) -> Result<Self, ()> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::Tensor => Ok(Self { shaped: s }),
            _ => Err(()),
        }
    }
}

impl<'s, 'a> ShapedType<'s, 'a> for TensorType<'s, 'a> {
    #[inline]
    fn shaped(&self) -> &'s Shaped<'a> {
        self.shaped
    }
}

impl<'s, 'a> TensorType<'s, 'a> {
    /// 编码属性（`tensor<4xf32, #enc>` 的 `#enc`；没写为 `None`）
    #[inline]
    pub fn encoding(&self) -> Option<&'s Attribute<'a>> {
        self.shaped.extras.first()
    }
}
