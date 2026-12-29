//! `!xegpu.mem_desc<..>` 与它的布局 `#xegpu.mem_layout<..>`（上游 `MemDescType`、`MemLayoutAttr`）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, AttrTrait, Context, Ty};

use crate::{Const, Cursor, ParseError, Printer, mlir};

/// `#xegpu.mem_layout<block = [16, 16], stride = [1, 32]>`
#[mlir::attr(
    "xegpu.mem_layout",
    format = custom
)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemLayout {
    /// 各项的字典，按名字排
    pub attrs: Attr,
}

impl MemLayout {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let mut items = p.list(">", |p| {
            let key = p.ident()?;
            p.expect("=")?;
            Ok((p.ctx().sym(key), p.attr()?))
        })?;
        items.sort_by_key(|a| p.ctx().sym_str(a.0));
        Ok(Self { attrs: p.ctx().attr(AttrData::Dict(items.into())) })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        let AttrData::Dict(items) = ctx.attr_data(self.attrs) else { return };
        let xs: Vec<String> = items.iter().map(|&(k, v)| format!("{} = {}", ctx.sym_str(k), Printer::attr_text(ctx, v))).collect();
        out.push_str(&format!("<{}>", xs.join(", ")));
    }

    /// 某项的整数数组（`stride`、`block`）
    pub fn ints(&self, ctx: &Context, key: &str) -> Option<Vec<i64>> {
        let AttrData::Dict(items) = ctx.attr_data(self.attrs) else { return None };
        Const::ints_of(ctx, items.iter().find(|(k, _)| ctx.sym_str(*k) == key)?.1)
    }
}

/// `!xegpu.mem_desc<形状x元素, #xegpu.mem_layout<..>>`
#[mlir::ty(
    "xegpu.mem_desc",
    format = custom
)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemDesc {
    /// 各维；动态维为 [`Shaped::DYNAMIC`](crate::Shaped::DYNAMIC)
    pub shape: Vec<i64>,
    pub elem: Ty,
    pub mem_layout: Option<MemLayout>,
}

impl MemDesc {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let (shape, elem) = p.shape_and_elem()?;
        let mut mem_layout = None;
        if p.eat(",") {
            let a = p.attr()?;
            mem_layout = MemLayout::of(a, p.ctx());
            if mem_layout.is_none() {
                return p.err("expected `#xegpu.mem_layout`");
            }
        }
        p.expect(">")?;
        Ok(Self { shape, elem, mem_layout })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&format!("<{}", Printer::shape_and_elem(ctx, &self.shape, self.elem)));
        if let Some(l) = &self.mem_layout {
            out.push_str(&format!(", {}", Printer::attr_text(ctx, l.attr(ctx))));
        }
        out.push('>');
    }

    /// `mem_layout` 里某项的整数数组（`stride`、`block`）
    pub fn layout_ints(&self, ctx: &Context, key: &str) -> Option<Vec<i64>> {
        self.mem_layout?.ints(ctx, key)
    }
}
