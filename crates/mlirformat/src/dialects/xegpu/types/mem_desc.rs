use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{AttrTrait, Context, Ty};

use crate::{Cursor, ParseError, Printer, mlir};
use crate::dialects::xegpu::MemLayout;

/// `!xegpu.mem_desc<形状x元素, #xegpu.mem_layout<..>>`
#[mlir::ty("xegpu.mem_desc")]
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
