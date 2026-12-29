//! sparse_tensor 方言的类型（上游 `SparseTensorTypes.td`）。

use alloc::format;
use alloc::string::String;

use mlircontext::{Attr, Context};

use crate::{Cursor, ParseError, Printer, mlir};

/// 稀疏存储的描述符 `!sparse_tensor.storage_specifier<#编码>`
#[mlir::ty(
    "sparse_tensor.storage_specifier",
    format = "`<` $encoding `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageSpecifierType {
    /// [`SparseEncoding`](super::SparseEncoding)
    pub encoding: Attr,
}

/// 遍历空间 `!sparse_tensor.iter_space<#编码, lvls = 0 to 2>`
#[mlir::ty(
    "sparse_tensor.iter_space",
    format = custom
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IterSpaceType {
    pub encoding: Attr,
    /// 层 `lo..hi`
    pub lo: u64,
    pub hi: u64,
}

/// 遍历空间里的迭代器 `!sparse_tensor.iterator<#编码, lvls = 0>`
#[mlir::ty(
    "sparse_tensor.iterator",
    format = custom
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IteratorType {
    pub encoding: Attr,
    /// 层 `lo..hi`
    pub lo: u64,
    pub hi: u64,
}

/// `<#编码, lvls = 层>`；只有一层时只写它
fn parse_levels(p: &mut Cursor<'_, '_>) -> Result<(Attr, u64, u64), ParseError> {
    p.expect("<")?;
    let encoding = p.attr()?;
    p.expect(",")?;
    if !p.eat_kw("lvls") {
        return p.err("expected `lvls`");
    }
    p.expect("=")?;
    let lo = p.number()?;
    let hi = if p.eat_kw("to") { p.number()? } else { lo + 1 };
    p.expect(">")?;
    Ok((encoding, lo, hi))
}

fn print_levels(ctx: &Context, encoding: Attr, lo: u64, hi: u64, out: &mut String) {
    let levels = if lo + 1 == hi { format!("{lo}") } else { format!("{lo} to {hi}") };
    out.push_str(&format!("<{}, lvls = {levels}>", Printer::attr_text(ctx, encoding)));
}

impl IterSpaceType {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        parse_levels(p).map(|(encoding, lo, hi)| Self { encoding, lo, hi })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        print_levels(ctx, self.encoding, self.lo, self.hi, out);
    }
}

impl IteratorType {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        parse_levels(p).map(|(encoding, lo, hi)| Self { encoding, lo, hi })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        print_levels(ctx, self.encoding, self.lo, self.hi, out);
    }
}
