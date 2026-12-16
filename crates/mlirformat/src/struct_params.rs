//! 方言属性 `#方言.名字<键 = 值, ..>`（MLIR `struct(params)` 的写法，如 `#llvm.memory_effects<..>`、`#nvvm.shape<..>`、
//! `#tosa.target_env<..>`）各项的结构化读法：属性在 [`Attribute`] 里存成名字 + 尖括号正文，读正文的逻辑只在这里。

use alloc::vec::Vec;

use mlircontext::Attribute;

use crate::text::split_top;

/// `struct(params)` 写法的方言属性的查询，实现在 [`Attribute`] 上
pub trait StructParams {
    /// 各项（键，值的写法）；不是方言属性为 `None`
    fn struct_params(&self) -> Option<Vec<(&str, &str)>>;

    /// 某一项的值的写法（如 `#llvm.memory_effects<.., argMem = read>` 的 `argMem` 为 `read`）
    fn struct_param(&self, key: &str) -> Option<&str>;

    /// 有一项满足 `pred`（键，值的写法）；值是嵌套属性（`#名字<..>` 或省略名字的 `<..>`）时也往里找
    fn struct_any_param(&self, pred: &dyn Fn(&str, &str) -> bool) -> bool;

    /// 值是嵌套属性的项 `key` 里的项 `inner`（如 `#llvm.blockaddress<.., tag = <id = 1>>` 的 tag 里的 id 为 `1`）
    fn struct_nested_param(&self, key: &str, inner: &str) -> Option<&str>;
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

/// 正文里有一项满足 `pred`，嵌套属性也找
fn any_in(body: &str, pred: &dyn Fn(&str, &str) -> bool) -> bool {
    items(body).into_iter().any(|(k, v)| pred(k, v) || nested(v).is_some_and(|b| any_in(b, pred)))
}

impl StructParams for Attribute<'_> {
    fn struct_params(&self) -> Option<Vec<(&str, &str)>> {
        let Attribute::Extended { ext, .. } = self else { return None };
        Some(items(ext.inner()?))
    }

    fn struct_param(&self, key: &str) -> Option<&str> {
        self.struct_params()?.into_iter().find(|(k, _)| *k == key).map(|(_, v)| v)
    }

    fn struct_any_param(&self, pred: &dyn Fn(&str, &str) -> bool) -> bool {
        let Attribute::Extended { ext, .. } = self else { return false };
        ext.inner().is_some_and(|b| any_in(b, pred))
    }

    fn struct_nested_param(&self, key: &str, inner: &str) -> Option<&str> {
        let v = self.struct_param(key)?;
        items(nested(v)?).into_iter().find(|(k, _)| *k == inner).map(|(_, v)| v)
    }
}
