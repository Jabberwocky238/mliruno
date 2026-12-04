#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- transfers (on the SSA) ----

fn rank(t: &crate::Type<'_>) -> Option<usize> {
    t.shaped()?.shape.as_ref().map(alloc::vec::Vec::len)
}

fn vector_of<'a>(shape: alloc::vec::Vec<crate::Dim>, elem: crate::Type<'a>) -> crate::Type<'a> {
    crate::Type::Shaped(alloc::boxed::Box::new(crate::Shaped { kind: crate::ShapedKind::Vector, shape: Some(shape), elem: alloc::boxed::Box::new(elem), extras: alloc::vec::Vec::new() }))
}

/// The mask type of a transfer of `vector` by `map`: `i1`s over the dims of the source the
/// map reads, as MLIR infers it
pub(super) fn mask_type<'a>(vector: &crate::Type<'a>, map: &str) -> Option<crate::Type<'a>> {
    let shape = vector.shaped()?.shape.as_ref()?;
    let m = crate::AffineMap::parse(map)?;
    let mut used: alloc::vec::Vec<(usize, usize)> = m.results.iter().enumerate().filter_map(|(j, e)| match e {
        crate::AffineExpr::Dim(i) => Some((*i as usize, j)),
        _ => None,
    }).collect();
    used.sort();
    Some(vector_of(used.iter().map(|(_, j)| shape[*j].clone()).collect(), crate::Type::I1))
}

/// The ranks of a transfer's minor identity: of the source, and of the vector but for the
/// dims of the source's elements where they are vectors (`getTransferMinorIdentityMap`)
pub(super) fn transfer_ranks(source: &crate::Type<'_>, vector: &crate::Type<'_>) -> Option<(usize, usize)> {
    let (n, k) = (rank(source)?, rank(vector)?);
    let inner = source.shaped().filter(|s| matches!(*s.elem, crate::Type::Shaped(ref e) if e.kind == crate::ShapedKind::Vector)).and_then(|s| rank(&s.elem)).unwrap_or(0);
    Some((n, k.checked_sub(inner)?))
}

/// The permutation map and `in_bounds` a transfer leaves out of its text, into `dict`; the map
pub(super) fn transfer_props<'a, O: crate::Registry<'a>>(p: &Parser<'a, '_, O>, dict: &mut alloc::vec::Vec<crate::NamedAttr<'a>>, source: &crate::Type<'a>, vector: &crate::Type<'a>) -> R<alloc::string::String> {
    use crate::op::{map_attr, map_text, minor_identity, named};
    let Some((n, k)) = transfer_ranks(source, vector) else { return p.err("a shaped source and a vector") };
    let body = match dict.iter().find(|a| a.name == "permutation_map").and_then(|a| a.value.as_ref()) {
        Some(a) => match map_text(p, a) {
            // the minor identity as the printer leaves it out (and MLIR writes it)
            Some(b) if crate::AffineMap::parse(&b).is_some_and(|m| crate::AffineMap::parse(&minor_identity(n, k)) == Some(m)) => {
                let body = minor_identity(n, k);
                let at = dict.iter().position(|a| a.name == "permutation_map").expect("the map");
                dict[at].value = Some(map_attr(p, &body));
                body
            }
            Some(b) => b,
            None => return p.err("expected an affine map"),
        },
        None => {
            let body = minor_identity(n, k);
            dict.push(named("permutation_map", map_attr(p, &body)));
            body
        }
    };
    if !dict.iter().any(|a| a.name == "in_bounds") {
        let results = crate::AffineMap::parse(&body).map_or(k, |m| m.results.len());
        dict.push(named("in_bounds", crate::Attribute::Array(alloc::vec![crate::Attribute::Bool(false); results])));
    }
    Ok(body)
}

/// The attributes a transfer prints: its discardable ones, the map but the minor identity,
/// `in_bounds` but all false
pub(super) fn transfer_shown<'a, O: crate::Registry<'a>>(p: &Printer<'_, '_, 'a, O>, op: mlircontext::OpId, map: &crate::Attribute<'_>, in_bounds: &crate::Attribute<'_>, source: &crate::Type<'_>, vector: &crate::Type<'_>) -> Option<alloc::vec::Vec<crate::NamedAttr<'a>>> {
    use crate::op::{map_shown, minor_identity, named};
    let (n, k) = transfer_ranks(source, vector)?;
    let text = map_shown(p, map)?;
    let identity = crate::AffineMap::parse(&text)? == crate::AffineMap::parse(&minor_identity(n, k))?;
    let all_false = matches!(in_bounds, crate::Attribute::Array(xs) if xs.iter().all(|x| *x == crate::Attribute::Bool(false)));
    let mut attrs = p.attributes(op);
    if !identity {
        attrs.push(named("permutation_map", crate::IntoStatic::into_static(map.clone())));
    }
    if !all_false {
        attrs.push(named("in_bounds", crate::IntoStatic::into_static(in_bounds.clone())));
    }
    attrs.sort_by(|a, b| a.name.cmp(&b.name));
    Some(attrs)
}




