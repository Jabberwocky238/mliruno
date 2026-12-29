//! sparse_tensor 方言的类型（上游 `SparseTensorTypes.td`）。

use alloc::format;
use alloc::string::String;

use mlircontext::{Attr, Context};

use crate::{Cursor, ParseError, Printer};

mod iter_space_type;
mod iterator_type;
mod storage_specifier_type;

pub use iter_space_type::IterSpaceType;
pub use iterator_type::IteratorType;
pub use storage_specifier_type::StorageSpecifierType;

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
