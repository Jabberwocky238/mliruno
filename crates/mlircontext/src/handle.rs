//! 驻留后的句柄：类型 [`Ty`]、属性 [`Attr`]、字符串 [`Sym`] 在 [`Interners`](crate::Interners) 里各存一份，IR 里只存 4 字节，
//! 比较句柄就是比较内容。句柄不实现 `Ord`：编号随并行调度而不确定，不许进产物次序。

use core::num::NonZeroU32;

/// 驻留的类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ty(u32);

/// 驻留的属性。内部存编号 + 1：`Option<Attr>` 也只有 4 字节（缺席的 property 为 `None`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Attr(NonZeroU32);

/// 驻留的字符串（op 名、符号名、位置等）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Sym(u32);

/// 预置的类型：编号固定，不用查表
impl Ty {
    pub const NONE: Ty = Ty(0);
    pub const I1: Ty = Ty(1);
    pub const I8: Ty = Ty(2);
    pub const I16: Ty = Ty(3);
    pub const I32: Ty = Ty(4);
    pub const I64: Ty = Ty(5);
    pub const INDEX: Ty = Ty(6);
    pub const F16: Ty = Ty(7);
    pub const BF16: Ty = Ty(8);
    pub const F32: Ty = Ty(9);
    pub const F64: Ty = Ty(10);

    #[inline]
    pub(crate) const fn at(id: u32) -> Self {
        Self(id)
    }

    /// 驻留表给的编号
    #[inline]
    pub const fn index(self) -> u32 {
        self.0
    }
}

/// `none`：op 结构体以 `Default` 建出、类型还没填时的值
impl Default for Ty {
    #[inline]
    fn default() -> Self {
        Ty::NONE
    }
}

impl Attr {
    /// 单元属性（预置）
    pub const UNIT: Attr = Attr(NonZeroU32::MIN);

    #[inline]
    pub(crate) const fn at(id: u32) -> Self {
        match NonZeroU32::new(id.wrapping_add(1)) {
            Some(n) => Self(n),
            None => panic!("属性编号溢出"),
        }
    }

    /// 驻留表给的编号
    #[inline]
    pub const fn index(self) -> u32 {
        self.0.get() - 1
    }
}

/// 单元属性
impl Default for Attr {
    #[inline]
    fn default() -> Self {
        Attr::UNIT
    }
}

impl Sym {
    /// 空串（预置）
    pub const EMPTY: Sym = Sym(0);

    #[inline]
    pub(crate) const fn at(id: u32) -> Self {
        Self(id)
    }

    /// 驻留表给的编号
    #[inline]
    pub const fn index(self) -> u32 {
        self.0
    }
}

/// 空串
impl Default for Sym {
    #[inline]
    fn default() -> Self {
        Sym::EMPTY
    }
}
