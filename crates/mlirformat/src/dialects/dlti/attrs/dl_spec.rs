use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Context, Ty};

use crate::mlir;
use crate::dialects::dlti::DlEntry;

/// 数据布局 `#dlti.dl_spec<键 = 值, ..>`
#[mlir::attr(
    "dlti.dl_spec",
    format = "`<` dl_entries($entries) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DlSpec {
    pub entries: Vec<DlEntry>,
}

impl DlSpec {
    /// 字符串键 `"key"` 的值
    pub fn string_entry(&self, ctx: &Context, key: &str) -> Option<Attr> {
        self.entries.iter().find(|e| matches!(ctx.attr_data(e.key), AttrData::Str { text, .. } if ctx.sym_str(*text) == key)).map(|e| e.value)
    }

    /// 类型键 `ty` 的值
    pub fn type_entry(&self, ctx: &Context, ty: Ty) -> Option<Attr> {
        self.entries.iter().find(|e| *ctx.attr_data(e.key) == AttrData::Type(ty)).map(|e| e.value)
    }
}
