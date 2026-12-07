//! memref 类型的视图（MLIR `MemRefType` / `BaseMemRefType`）。

use crate::{Attribute, Shaped, ShapedKind, ShapedType, StridedLayout, Type};

/// memref 类型的视图：`MemRefType::try_from(&ty)` 相当于 MLIR 的 `dyn_cast<BaseMemRefType>`（有秩、无秩都算）
#[derive(Debug, Clone, Copy)]
pub struct MemRefType<'s, 'a> {
    shaped: &'s Shaped<'a>,
}

impl<'s, 'a> TryFrom<&'s Type<'a>> for MemRefType<'s, 'a> {
    type Error = ();

    #[inline]
    fn try_from(t: &'s Type<'a>) -> Result<Self, ()> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => Ok(Self { shaped: s }),
            _ => Err(()),
        }
    }
}

impl<'s, 'a> ShapedType<'s, 'a> for MemRefType<'s, 'a> {
    #[inline]
    fn shaped(&self) -> &'s Shaped<'a> {
        self.shaped
    }
}

impl<'s, 'a> MemRefType<'s, 'a> {
    /// 布局属性（`strided<..>` / `affine_map<..>`；没写为 `None`，即恒等布局）
    #[inline]
    pub fn layout(&self) -> Option<&'s Attribute<'a>> {
        self.shaped.layout()
    }

    /// `strided<..>` 布局
    #[inline]
    pub fn strided(&self) -> Option<StridedLayout> {
        self.shaped.strided()
    }

    /// 内存空间（没写为 `None`）
    #[inline]
    pub fn memory_space(&self) -> Option<&'s Attribute<'a>> {
        self.shaped.memory_space()
    }
}
