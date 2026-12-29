use alloc::string::String;

use mlircontext::{Attr, Context};

use crate::{Cursor, ParseError, mlir};
use super::{parse_levels, print_levels};

/// 遍历空间里的迭代器 `!sparse_tensor.iterator<#编码, lvls = 0>`
#[mlir::ty("sparse_tensor.iterator")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IteratorType {
    pub encoding: Attr,
    /// 层 `lo..hi`
    pub lo: u64,
    pub hi: u64,
}

impl IteratorType {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        parse_levels(p).map(|(encoding, lo, hi)| Self { encoding, lo, hi })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        print_levels(ctx, self.encoding, self.lo, self.hi, out);
    }
}
