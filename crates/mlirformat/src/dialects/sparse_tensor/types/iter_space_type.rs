use alloc::string::String;

use mlircontext::{Attr, Context};

use crate::{Cursor, ParseError, mlir};
use super::{parse_levels, print_levels};

/// 遍历空间 `!sparse_tensor.iter_space<#编码, lvls = 0 to 2>`
#[mlir::ty("sparse_tensor.iter_space")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IterSpaceType {
    pub encoding: Attr,
    /// 层 `lo..hi`
    pub lo: u64,
    pub hi: u64,
}

impl IterSpaceType {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        parse_levels(p).map(|(encoding, lo, hi)| Self { encoding, lo, hi })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        print_levels(ctx, self.encoding, self.lo, self.hi, out);
    }
}
