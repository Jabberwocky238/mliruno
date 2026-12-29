//! 属性的内容 [`AttrData`]：与 [`TypeData`](crate::TypeData) 对称，子属性、类型、名字都是句柄，哈希与比较都是浅的。
//! 常量存数值，不存写法。

use alloc::boxed::Box;

use crate::{Attr, FloatKind, Sym, Ty};

/// 属性的内容
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AttrData {
    Unit,
    Bool(bool),
    /// 整数。有符号、无符号约定与不带类型的存有符号值，无符号类型存无符号值；放不进 `i64` 的用 [`Self::WideInt`]
    Int { value: i64, ty: Option<Ty> },
    /// 放不进 `i64` 的整数：补码，低位的字在前。能放进 `i64` 的不许这样存（同一个值只能有一种内容），经 [`Self::int`] 建
    WideInt { words: Box<[u64]>, ty: Option<Ty> },
    /// 浮点按位存（低 64 位在前），NaN 按位相等，`0` 与 `-0` 不同
    Float { kind: FloatKind, bits: [u64; 2], ty: Option<Ty> },
    /// 字符串的内容（转义已展开）
    Str { text: Sym, ty: Option<Ty> },
    Type(Ty),
    Array(Box<[Attr]>),
    /// 名字与值，按写入次序
    Dict(Box<[(Sym, Attr)]>),
    /// `@a::@b`
    SymbolRef(Box<[Sym]>),
    /// 稠密数组：整数存值，浮点存位
    DenseArray { elem: Ty, values: Box<[i64]> },
    /// 内建属性（`affine_map<..>`、`dense<..>`、`strided<..>`）：正文由格式层解释
    Builtin { name: Sym, body: Sym, ty: Option<Ty> },
    /// 方言属性 `#方言.名字<参数, ..>`：`name` 带方言前缀
    Extended { name: Sym, params: Box<[Attr]>, ty: Option<Ty> },
}

impl AttrData {
    /// 整数 `value`：放得进 `i64` 的存 [`Self::Int`]，否则存 [`Self::WideInt`]
    pub fn int(value: i128, ty: Option<Ty>) -> Self {
        match i64::try_from(value) {
            Ok(value) => AttrData::Int { value, ty },
            Err(_) => AttrData::WideInt { words: Box::from([value as u64, (value >> 64) as u64]), ty },
        }
    }

    /// 放得进 `i64` 的整数的值
    #[inline]
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            AttrData::Int { value, .. } => Some(*value),
            _ => None,
        }
    }

    /// 布尔值：`true` / `false`，或整数（非零为真）
    #[inline]
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            AttrData::Bool(b) => Some(*b),
            AttrData::Int { value, .. } => Some(*value != 0),
            AttrData::WideInt { .. } => Some(true),
            _ => None,
        }
    }

    /// 自带的类型（`true` / `false` 为 `i1`）
    #[inline]
    pub fn own_type(&self) -> Option<Ty> {
        match self {
            AttrData::Bool(_) => Some(Ty::I1),
            AttrData::Int { ty, .. }
            | AttrData::WideInt { ty, .. }
            | AttrData::Float { ty, .. }
            | AttrData::Str { ty, .. }
            | AttrData::Builtin { ty, .. }
            | AttrData::Extended { ty, .. } => *ty,
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 整数只在放不进 `i64` 时换存法，边界两侧各一
    #[test]
    fn int_storage_is_canonical() {
        assert_eq!(AttrData::int(i128::from(i64::MIN), None).as_i64(), Some(i64::MIN));
        let over = AttrData::int(i128::from(i64::MAX) + 1, Some(Ty::I64));
        assert_eq!(over, AttrData::WideInt { words: Box::from([1 << 63, 0]), ty: Some(Ty::I64) });
        assert_eq!((over.as_i64(), over.as_bool(), over.own_type()), (None, Some(true), Some(Ty::I64)));
        assert_eq!(AttrData::int(i128::from(i64::MIN) - 1, None), AttrData::WideInt { words: Box::from([i64::MAX as u64, u64::MAX]), ty: None });
    }

    #[test]
    fn values_of_other_kinds() {
        assert_eq!(AttrData::Bool(false).as_bool(), Some(false));
        assert_eq!(AttrData::Bool(true).own_type(), Some(Ty::I1));
        assert_eq!(AttrData::int(0, None).as_bool(), Some(false));
        assert_eq!((AttrData::Unit.as_bool(), AttrData::Type(Ty::I32).as_i64(), AttrData::Unit.own_type()), (None, None, None));
    }
}
