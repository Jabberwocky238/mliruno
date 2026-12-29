//! llvm 方言属性里非 `struct(params)` 写法的结构化查询（`键 = 值` 写法的通用读法见 [`crate::StructParams`]）：
//! 属性存成名字 + 尖括号正文（见 [`crate::Body`]），读正文的逻辑只在这里。

use mlircontext::{Attr, Interners};

use crate::Body;

/// llvm 方言属性的查询，实现在 [`Attr`] 上（数据在 mlircontext，解释在方言；同 [`super::LlvmPtr`] 等类型）
pub trait LlvmAttr {
    /// `#llvm.constant_range<iN, lo, hi>` 的 (lo, hi)；不是这种属性、或读不出时为 `None`
    fn llvm_constant_range(self, itn: &Interners) -> Option<(i128, i128)>;
}

impl LlvmAttr for Attr {
    fn llvm_constant_range(self, itn: &Interners) -> Option<(i128, i128)> {
        let mut parts = Body::of(itn, self, "llvm.constant_range")?.strip_prefix('<')?.strip_suffix('>')?.split(',').map(str::trim);
        let (_, lo, hi) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() {
            return None;
        }
        Some((lo.parse().ok()?, hi.parse().ok()?))
    }
}
