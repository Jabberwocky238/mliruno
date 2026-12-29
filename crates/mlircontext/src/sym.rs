//! 驻留的字符串 [`Sym`]。与 [`Ty`](crate::Ty)、[`Attr`](crate::Attr) 一样，内容在 [`Interners`](crate::Interners) 里各存一份，
//! IR 里只存 4 字节，比较句柄就是比较内容；不实现 `Ord`：编号随并行调度而不确定，不许进产物次序。

/// 驻留的字符串（op 名、符号名、位置等）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Sym(u32);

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
