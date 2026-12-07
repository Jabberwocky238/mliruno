//! [`crate::Table`] 一个键下的项：常见的只有一项时不多一层 `Vec` 间接。

use alloc::boxed::Box;
use alloc::vec::Vec;

/// 一个键下登记的项
pub enum Entries<H: ?Sized> {
    One(Box<H>),
    Many(Vec<Box<H>>),
}

impl<H: ?Sized> Entries<H> {
    /// 第一项
    #[inline]
    pub(crate) fn first(&self) -> Option<&H> {
        match self {
            Self::One(h) => Some(h),
            Self::Many(v) => v.first().map(|h| &**h),
        }
    }

    /// 全部项
    #[inline]
    pub(crate) fn all(&self) -> &[Box<H>] {
        match self {
            Self::One(h) => core::slice::from_ref(h),
            Self::Many(v) => v,
        }
    }

    /// 转成可追加的列表
    pub(crate) fn list_mut(&mut self) -> &mut Vec<Box<H>> {
        if let Self::One(_) = self {
            let Self::One(h) = core::mem::replace(self, Self::Many(Vec::new())) else { unreachable!() };
            *self = Self::Many(alloc::vec![h]);
        }
        match self {
            Self::Many(v) => v,
            Self::One(_) => unreachable!(),
        }
    }
}
