use super::*;

/// Writes `^bb1(%a, %b : i32, i32)`
pub(super) fn dest<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, b: BlockId, vs: &[ValueId], tys: &[Type<'_>]) -> fmt::Result {
    p.successor(b)?;
    if vs.is_empty() {
        return Ok(());
    }
    p.write_char('(')?;
    p.values(vs, ", ")?;
    p.write_str(" : ")?;
    for (i, t) in tys.iter().enumerate() {
        write!(p, "{}{t}", if i > 0 { ", " } else { "" })?;
    }
    p.write_char(')')
}
