#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// Writes ` ins(%a, %b : t, u)`
pub(super) fn operands<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, kw: &str, vs: &[ValueId], tys: &[Type<'_>]) -> fmt::Result {
    write!(p, " {kw}(")?;
    p.values(vs, ", ")?;
    write!(p, " : {})", Sep(tys, ", "))
}

