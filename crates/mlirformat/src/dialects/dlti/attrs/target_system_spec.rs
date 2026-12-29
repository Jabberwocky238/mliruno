use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::Context;

use crate::{Cursor, ParseError, mlir};
use crate::dialects::dlti::DlEntry;

/// 整个系统 `#dlti.target_system_spec<"CPU" = #dlti.target_device_spec<..>, ..>`
#[mlir::attr("dlti.target_system_spec")]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TargetSystemSpec {
    pub entries: Vec<DlEntry>,
}

impl TargetSystemSpec {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        Ok(Self { entries: DlEntry::list(p)? })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        DlEntry::print_list(&self.entries, ctx, out);
    }
}
