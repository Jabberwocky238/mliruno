#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from scf_ops.rs ----

/// `(%i, %j)`: names
pub(super) fn ivs<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Vec<String>> {
    p.expect("(")?;
    let mut names = Vec::new();
    while !p.eat(")") {
        names.push(String::from(p.sigil('%')?));
        p.eat(",");
    }
    Ok(names)
}

/// Whether `r` has at most `max` blocks, none with arguments
pub(super) fn plain<'a, O: crate::Registry<'a>>(p: &Printer<'_, '_, 'a, O>, r: RegionId, max: usize) -> bool {
    let blocks = p.blocks_of(r);
    blocks.len() <= max && blocks.iter().all(|b| p.args_of(*b).is_empty())
}

/// Writes `%arg = %init` pairs
pub(super) fn bind<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, args: &[ValueId], inits: &[ValueId]) -> fmt::Result {
    for (i, (a, v)) in args.iter().zip(inits).enumerate() {
        if i > 0 {
            p.write_str(", ")?;
        }
        p.value(*a)?;
        p.write_str(" = ")?;
        p.value(*v)?;
    }
    Ok(())
}
