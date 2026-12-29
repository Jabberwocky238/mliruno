//! dlti 方言（数据布局描述）：mliruno 不登记 dlti 的 op，这里只有 `#dlti.dl_spec<..>` 的结构化读法（[`DlSpec`]）。
//! 属性在 IR 里是方言属性（名字 + 尖括号正文），读正文的逻辑只在这里，pass 不在打印文本里找键。

use alloc::vec::Vec;

use mlircontext::{Attribute, Interners, Ty};

use crate::text::{parse_attr, parse_type, split_top};

/// `#dlti.dl_spec<键 = 值, ..>`：键是字符串（`"dlti.stack_alignment"`）或类型（`!llvm.ptr<3>`、`i64`）；
/// 旧写法 `#dlti.dl_entry<键, 值>` 也认
pub struct DlSpec<'s> {
    entries: Vec<(&'s str, &'s str)>,
}

impl<'s> DlSpec<'s> {
    /// 属性是 `#dlti.dl_spec<..>` 时读出各项（键、值的写法）
    pub fn of(a: &'s Attribute<'_>) -> Option<Self> {
        let Attribute::Extended { ext, .. } = a else { return None };
        if &*ext.name != "dlti.dl_spec" {
            return None;
        }
        let mut entries = Vec::new();
        let mut rest = ext.inner()?.trim();
        while !rest.is_empty() {
            let (item, after) = split_top(rest).unwrap_or((rest, ""));
            let item = item.trim();
            let kv = match item.strip_prefix("#dlti.dl_entry<").and_then(|b| b.strip_suffix('>')) {
                Some(b) => split_top(b),
                None => item.split_once('='),
            };
            if let Some((k, v)) = kv {
                entries.push((k.trim(), v.trim()));
            }
            rest = after.trim();
        }
        Some(Self { entries })
    }

    /// 字符串键 `"key"` 的值
    pub fn string_entry(&self, itn: &Interners, key: &str) -> Option<Attribute<'static>> {
        let (_, v) = self.entries.iter().find(|(k, _)| k.strip_prefix('"').and_then(|k| k.strip_suffix('"')) == Some(key))?;
        parse_attr(itn, v).ok()
    }

    /// 类型键 `ty` 的值（键按类型比，不比写法）
    pub fn type_entry(&self, itn: &Interners, ty: Ty) -> Option<Attribute<'static>> {
        let (_, v) = self.entries.iter().find(|(k, _)| !k.starts_with('"') && parse_type(itn, k).is_ok_and(|t| t == ty))?;
        parse_attr(itn, v).ok()
    }
}
