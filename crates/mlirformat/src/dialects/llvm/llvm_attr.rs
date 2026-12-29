//! llvm 方言属性里非 `struct(params)` 写法的结构化查询（`键 = 值` 写法的通用读法见 [`crate::StructParams`]）：
//! 属性在 [`Attribute`] 里存成名字 + 尖括号正文（[`Attribute::Extended`]），读正文的逻辑只在这里。

use mlircontext::Attribute;

/// llvm 方言属性的查询，实现在 [`Attribute`] 上（数据在 mlircontext，解释在方言；同 [`super::LlvmPtr`] 等类型）
pub trait LlvmAttr {
    /// `#llvm.constant_range<iN, lo, hi>` 的 (lo, hi)；不是这种属性、或读不出时为 `None`
    fn llvm_constant_range(&self) -> Option<(i128, i128)>;
}

impl LlvmAttr for Attribute<'_> {
    fn llvm_constant_range(&self) -> Option<(i128, i128)> {
        let Attribute::Extended { ext, .. } = self else { return None };
        if &*ext.name != "llvm.constant_range" {
            return None;
        }
        let mut parts = ext.inner()?.split(',').map(str::trim);
        let (_, lo, hi) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() {
            return None;
        }
        Some((lo.parse().ok()?, hi.parse().ok()?))
    }
}
