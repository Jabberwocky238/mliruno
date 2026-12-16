//! llvm 方言参数式属性（`#llvm.memory_effects<..>`、`#llvm.loop_annotation<..>` 等，`键 = 值` 逗号分隔）的结构化查询：
//! 属性在 [`Attribute`] 里存成名字 + 尖括号正文（[`Attribute::Extended`]），读正文的逻辑只在这里。

use alloc::vec::Vec;

use mlircontext::Attribute;

use crate::text::split_top;

/// llvm 方言参数式属性的查询，实现在 [`Attribute`] 上（数据在 mlircontext，解释在方言；同 [`super::LlvmType`]）
pub trait LlvmAttr {
    /// `#llvm.xxx<键 = 值, ..>` 的各项（键，值的写法）；不是 llvm 方言属性为 `None`
    fn llvm_params(&self) -> Option<Vec<(&str, &str)>>;

    /// 某一项的值的写法（如 `#llvm.memory_effects<.., argMem = read>` 的 `argMem` 为 `read`）
    fn llvm_param(&self, key: &str) -> Option<&str>;

    /// 有一项满足 `pred`（键，值的写法）；值是嵌套属性（`#llvm.xxx<..>` 或省略名字的 `<..>`）时也往里找
    fn llvm_any_param(&self, pred: &dyn Fn(&str, &str) -> bool) -> bool;
}

/// 正文（不含尖括号）的各项
fn items(body: &str) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    let mut rest = body.trim();
    while !rest.is_empty() {
        let (item, after) = split_top(rest).unwrap_or((rest, ""));
        if let Some((k, v)) = item.split_once('=') {
            out.push((k.trim(), v.trim()));
        }
        rest = after.trim();
    }
    out
}

/// 值是嵌套属性（`#名字<..>` 或 `<..>`）时的正文
fn nested(v: &str) -> Option<&str> {
    let v = if v.starts_with('#') { &v[v.find('<')?..] } else { v };
    v.strip_prefix('<')?.strip_suffix('>')
}

/// 正文里有一项满足 `pred`，嵌套的 `#llvm.xxx<..>` 也找
fn any_in(body: &str, pred: &dyn Fn(&str, &str) -> bool) -> bool {
    items(body).into_iter().any(|(k, v)| {
        // 嵌套的属性写成 `#llvm.loop_unroll<..>` 或省略名字的 `<..>`（struct 参数的写法）
        pred(k, v) || nested(v).is_some_and(|b| any_in(b, pred))
    })
}

impl LlvmAttr for Attribute<'_> {
    fn llvm_params(&self) -> Option<Vec<(&str, &str)>> {
        let Attribute::Extended { ext, .. } = self else { return None };
        if !ext.name.starts_with("llvm.") {
            return None;
        }
        Some(items(ext.inner()?))
    }

    fn llvm_param(&self, key: &str) -> Option<&str> {
        self.llvm_params()?.into_iter().find(|(k, _)| *k == key).map(|(_, v)| v)
    }

    fn llvm_any_param(&self, pred: &dyn Fn(&str, &str) -> bool) -> bool {
        let Attribute::Extended { ext, .. } = self else { return false };
        ext.name.starts_with("llvm.") && ext.inner().is_some_and(|b| any_in(b, pred))
    }
}
