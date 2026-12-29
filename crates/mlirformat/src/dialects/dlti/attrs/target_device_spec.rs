use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::Context;

use crate::{Cursor, ParseError, mlir};
use crate::dialects::dlti::DlEntry;

/// 一个设备 `#dlti.target_device_spec<键 = 值, ..>`
#[mlir::attr("dlti.target_device_spec")]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TargetDeviceSpec {
    pub entries: Vec<DlEntry>,
}

impl TargetDeviceSpec {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        Ok(Self { entries: DlEntry::list(p)? })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        DlEntry::print_list(&self.entries, ctx, out);
    }
}
