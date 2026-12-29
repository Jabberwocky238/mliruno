use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::Context;

use crate::{Cursor, ParseError, mlir};
use crate::dialects::dlti::DlEntry;

/// `#dlti.map<键 = 值, ..>`
#[mlir::attr("dlti.map")]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DltiMap {
    pub entries: Vec<DlEntry>,
}

impl DltiMap {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        Ok(Self { entries: DlEntry::list(p)? })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        DlEntry::print_list(&self.entries, ctx, out);
    }
}
