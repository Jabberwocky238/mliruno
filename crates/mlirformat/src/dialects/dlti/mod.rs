//! dlti 方言（数据布局与目标描述）：只有属性，没有 op。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, AttrTrait, Context, Ty};

use crate::{Cursor, ParseError, Printer, mlir};

#[mlir::dialect(
    "dlti",
    attrs(
        DlEntry,
        DlSpec,
        DltiMap,
        TargetDeviceSpec,
        TargetSystemSpec
    )
)]
pub struct DltiDialect;

impl DltiDialect {
    /// 本方言没有 op，登记的只有属性
    pub fn all() -> Self {
        Self::default()
    }
}

/// 一项 `#dlti.dl_entry<键, 值>`；键是字符串（`"dlti.stack_alignment"`）或类型（`!llvm.ptr<3>`、`i64`）
#[mlir::attr(
    "dlti.dl_entry",
    format = "`<` $key `,` $value `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DlEntry {
    pub key: Attr,
    pub value: Attr,
}

/// 数据布局 `#dlti.dl_spec<键 = 值, ..>`
#[mlir::attr(
    "dlti.dl_spec",
    format = custom
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DlSpec {
    pub entries: Vec<DlEntry>,
}

/// `#dlti.map<键 = 值, ..>`
#[mlir::attr(
    "dlti.map",
    format = custom
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DltiMap {
    pub entries: Vec<DlEntry>,
}

/// 一个设备 `#dlti.target_device_spec<键 = 值, ..>`
#[mlir::attr(
    "dlti.target_device_spec",
    format = custom
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TargetDeviceSpec {
    pub entries: Vec<DlEntry>,
}

/// 整个系统 `#dlti.target_system_spec<"CPU" = #dlti.target_device_spec<..>, ..>`
#[mlir::attr(
    "dlti.target_system_spec",
    format = custom
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TargetSystemSpec {
    pub entries: Vec<DlEntry>,
}

impl DlEntry {
    /// `<键 = 值, ..>`；一项也可以写成 `#dlti.dl_entry<键, 值>`
    fn list(p: &mut Cursor<'_, '_>) -> Result<Vec<Self>, ParseError> {
        p.expect("<")?;
        p.list(">", |p| {
            let key = p.attr()?;
            if let Some(e) = Self::of(key, p.ctx()) {
                return Ok(e);
            }
            p.expect("=")?;
            Ok(Self { key, value: p.attr()? })
        })
    }

    fn print_list(entries: &[Self], ctx: &Context, out: &mut String) {
        let items: Vec<String> = entries.iter().map(|e| format!("{} = {}", Printer::attr_text(ctx, e.key), Printer::attr_text(ctx, e.value))).collect();
        out.push_str(&format!("<{}>", items.join(", ")));
    }
}

impl DlSpec {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        Ok(Self { entries: DlEntry::list(p)? })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        DlEntry::print_list(&self.entries, ctx, out);
    }

    /// 字符串键 `"key"` 的值
    pub fn string_entry(&self, ctx: &Context, key: &str) -> Option<Attr> {
        self.entries.iter().find(|e| matches!(ctx.attr_data(e.key), AttrData::Str { text, .. } if ctx.sym_str(*text) == key)).map(|e| e.value)
    }

    /// 类型键 `ty` 的值
    pub fn type_entry(&self, ctx: &Context, ty: Ty) -> Option<Attr> {
        self.entries.iter().find(|e| *ctx.attr_data(e.key) == AttrData::Type(ty)).map(|e| e.value)
    }
}

impl DltiMap {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        Ok(Self { entries: DlEntry::list(p)? })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        DlEntry::print_list(&self.entries, ctx, out);
    }
}

impl TargetDeviceSpec {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        Ok(Self { entries: DlEntry::list(p)? })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        DlEntry::print_list(&self.entries, ctx, out);
    }
}

impl TargetSystemSpec {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        Ok(Self { entries: DlEntry::list(p)? })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        DlEntry::print_list(&self.entries, ctx, out);
    }
}
