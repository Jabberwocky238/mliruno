use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrTrait, Context};

use crate::{Cursor, ParseError, Printer, mlir};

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

impl DlEntry {
    /// `<键 = 值, ..>`；一项也可以写成 `#dlti.dl_entry<键, 值>`
    pub(super) fn list(p: &mut Cursor<'_, '_>) -> Result<Vec<Self>, ParseError> {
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

    pub(super) fn print_list(entries: &[Self], ctx: &Context, out: &mut String) {
        let items: Vec<String> = entries.iter().map(|e| format!("{} = {}", Printer::attr_text(ctx, e.key), Printer::attr_text(ctx, e.value))).collect();
        out.push_str(&format!("<{}>", items.join(", ")));
    }
}
