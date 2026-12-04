#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Read;
use super::*;

// ---- from sparse_tensor_ops.rs ----

/// The levels an iteration space type `!sparse_tensor.iter_space<#e, lvls = 0 to 2>` spans
pub(super) fn space_dim(t: &Type<'_>) -> Option<usize> {
    let text = t.to_string();
    let lvls = text.split("lvls = ").nth(1)?;
    let lvls = lvls.trim_end_matches('>').trim();
    match lvls.split_once(" to ") {
        Some((lo, hi)) => hi.trim().parse::<usize>().ok()?.checked_sub(lo.trim().parse().ok()?),
        None => lvls.parse::<usize>().ok().map(|_| 1),
    }
}

/// The iterator type of an iteration space type
pub(super) fn iterator_ty<'a, O: crate::Registry<'a>>(p: &Parser<'a, '_, O>, space: &Type<'_>) -> R<Type<'a>> {
    let text = space.to_string().replacen("!sparse_tensor.iter_space<", "!sparse_tensor.iterator<", 1);
    match Type::from_text(text.as_str()) {
        Ok(t) => Ok(t.owned()),
        Err(e) => p.err(e.msg),
    }
}

/// `_` or `%x` for each of `size` places, `, ` between: the bits of `set` the arguments `args` in
/// turn
pub(super) fn print_defined<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, size: usize, args: &[ValueId], set: u64) -> fmt::Result {
    if set == 0 {
        return Ok(());
    }
    let mut next = args.iter();
    for i in 0..size {
        if i > 0 {
            p.write_str(", ")?;
        }
        match next.clone().next() {
            Some(a) if set & (1 << i) != 0 => {
                next.next();
                p.value(*a)?;
            }
            _ => p.write_char('_')?,
        }
    }
    Ok(())
}

/// `_` or `%x` items, `, ` between, up to `close` when it is given: the set of those named and
/// their names
pub(super) fn parse_defined<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>, close: Option<&str>) -> R<(u64, Vec<String>)> {
    let (mut set, mut names) = (0u64, Vec::new());
    if let Some(c) = close
        && p.eat(c)
    {
        return Ok((set, names));
    }
    p.ws();
    if close.is_none() && p.at(b'{') {
        return Ok((set, names));
    }
    let mut i = 0;
    loop {
        p.ws();
        if !p.eat_kw("_") {
            names.push(String::from(p.sigil('%')?));
            set |= 1 << i;
        }
        i += 1;
        if !p.eat(",") {
            break;
        }
    }
    if let Some(c) = close {
        p.expect(c)?;
    }
    Ok((set, names))
}
