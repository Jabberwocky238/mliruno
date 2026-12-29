use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Context};

use crate::{Const, Cursor, ParseError, Printer, mlir};

/// `#xegpu.mem_layout<block = [16, 16], stride = [1, 32]>`
#[mlir::attr("xegpu.mem_layout")]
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
