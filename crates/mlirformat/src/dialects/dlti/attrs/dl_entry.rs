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

/// 指令 `dl_entries`：`键 = 值, ..`；一项也可以写成 `#dlti.dl_entry<键, 值>`
impl Cursor<'_, '_> {
    pub(crate) fn dl_entries(&mut self) -> Result<Vec<DlEntry>, ParseError> {
        self.until_close(|p| {
            let key = p.attr()?;
            if let Some(e) = DlEntry::of(key, p.ctx()) {
                return Ok(e);
            }
            p.expect("=")?;
            Ok(DlEntry { key, value: p.attr()? })
        })
    }
}

impl Printer<'_> {
    pub(crate) fn dl_entries(ctx: &Context, entries: &[DlEntry]) -> String {
        let items: Vec<String> = entries.iter().map(|e| format!("{} = {}", Printer::attr_text(ctx, e.key), Printer::attr_text(ctx, e.value))).collect();
        items.join(", ")
    }
}
