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

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// The vector ops of a custom form of MLIR's C++ over their generated structs: transfers,
/// contraction, outer product and mask
mod by_hand {
    use crate::{AffineExpr, AffineMap};
    use crate::{ir::Operation, Attribute, Dim, FunctionType, NamedAttr, Shaped, ShapedKind, Type, Str};
    use crate::op::{self as hand, by_hand, map_attr, map_shown, map_text, minor_identity, named, prop, segments, split, visible};
    use crate::parse::{Parser, R};
    use crate::print::Printer;
    use crate::vector;
    use alloc::boxed::Box;
    use alloc::string::String;
    use alloc::vec;
    use alloc::vec::Vec;
    use core::fmt::{self, Write};

    pub fn templates() -> Vec<Template> {
        vec![
            by_hand(vector::TransferReadOp::template(), parse_read, print_read),
            by_hand(vector::TransferWriteOp::template(), parse_write, print_write),
            by_hand(vector::ContractionOp::template(), parse_contract, print_contract),
            by_hand(vector::OuterProductOp::template(), parse_outer, print_outer),
            by_hand(vector::MaskOp::template(), parse_mask, print_mask),
        ]
    }

    fn rank(t: &Type<'_>) -> Option<usize> {
        t.shaped()?.shape.as_ref().map(Vec::len)
    }

    fn vector_of<'a>(shape: Vec<Dim>, elem: Type<'a>) -> Type<'a> {
        Type::Shaped(Box::new(Shaped { kind: ShapedKind::Vector, shape: Some(shape), elem: Box::new(elem), extras: Vec::new() }))
    }

    /// The mask type of a transfer of `vector` by `map`: `i1`s over the dims of the source the
    /// map reads, as MLIR infers it
    fn mask_type<'a>(vector: &Type<'a>, map: &str) -> Option<Type<'a>> {
        let shape = vector.shaped()?.shape.as_ref()?;
        let m = AffineMap::parse(map)?;
        let mut used: Vec<(usize, usize)> = m.results.iter().enumerate().filter_map(|(j, e)| match e {
            AffineExpr::Dim(i) => Some((*i as usize, j)),
            _ => None,
        }).collect();
        used.sort();
        Some(vector_of(used.iter().map(|(_, j)| shape[*j].clone()).collect(), Type::I1))
    }

    /// The ranks of a transfer's minor identity: of the source, and of the vector but for the
    /// dims of the source's elements where they are vectors (`getTransferMinorIdentityMap`)
    fn transfer_ranks(source: &Type<'_>, vector: &Type<'_>) -> Option<(usize, usize)> {
        let (n, k) = (rank(source)?, rank(vector)?);
        let inner = source.shaped().filter(|s| matches!(*s.elem, Type::Shaped(ref e) if e.kind == crate::ShapedKind::Vector)).and_then(|s| rank(&s.elem)).unwrap_or(0);
        Some((n, k.checked_sub(inner)?))
    }

    /// The permutation map and `in_bounds` a transfer leaves out of its text
    fn transfer_props<'a, O: crate::Registry<'a>>(p: &Parser<'a, '_, O>, dict: &mut Vec<NamedAttr<'a>>, source: &Type<'a>, vector: &Type<'a>) -> R<String> {
        let Some((n, k)) = transfer_ranks(source, vector) else { return p.err("a shaped source and a vector") };
        let body = match dict.iter().find(|a| a.name == "permutation_map").and_then(|a| a.value.as_ref()) {
            Some(a) => match map_text(p, a) {
                // the minor identity as the printer leaves it out (and MLIR writes it)
                Some(b) if AffineMap::parse(&b).is_some_and(|m| AffineMap::parse(&minor_identity(n, k)) == Some(m)) => {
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
            let results = AffineMap::parse(&body).map_or(k, |m| m.results.len());
            dict.push(named("in_bounds", Attribute::Array(vec![Attribute::Bool(false); results])));
        }
        Ok(body)
    }

    /// The attributes a transfer prints: the map but the minor identity, `in_bounds` but all
    /// false
    fn transfer_shown<'a, O: crate::Registry<'a>>(p: &Printer<'_, '_, 'a, O>, op: &Operation<'a>, source: &Type<'_>, vector: &Type<'_>) -> Option<Vec<NamedAttr<'a>>> {
        let (n, k) = transfer_ranks(source, vector)?;
        let map = map_shown(p, prop(op, "permutation_map")?)?;
        let identity = AffineMap::parse(&map)? == AffineMap::parse(&minor_identity(n, k))?;
        let all_false = matches!(prop(op, "in_bounds")?, Attribute::Array(xs) if xs.iter().all(|x| *x == Attribute::Bool(false)));
        let mut elide = vec!["operandSegmentSizes"];
        if identity {
            elide.push("permutation_map");
        }
        if all_false {
            elide.push("in_bounds");
        }
        Some(visible(op, &elide))
    }

    /// `vector.transfer_read %src[%i, %j], %pad[, %mask] {..} : memref<..>, vector<..>`
    fn parse_read<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
        let source = p.value()?;
        p.expect("[")?;
        let indices = p.list("]", |p| p.value())?;
        p.expect(",")?;
        let padding = p.value()?;
        let mask = if p.eat(",") { Some(p.value()?) } else { None };
        let mut dict = p.opt_dict()?;
        p.expect(":")?;
        let source_ty = p.ty()?;
        p.expect(",")?;
        let vector_ty = p.ty()?;
        let map = transfer_props(p, &mut dict, &source_ty, &vector_ty)?;
        let Some(elem) = source_ty.shaped().map(|s| (*s.elem).clone()) else { return p.err("a shaped source") };
        let mut inputs = vec![source_ty];
        inputs.extend(indices.iter().map(|_| Type::Index));
        inputs.push(elem);
        let mut operands = vec![source];
        operands.extend(&indices);
        operands.push(padding);
        if let Some(m) = mask {
            let Some(t) = mask_type(&vector_ty, &map) else { return p.err("a mask type") };
            operands.push(m);
            inputs.push(t);
        }
        let props = vec![segments(&[1, indices.len(), 1, usize::from(mask.is_some())])];
        let (properties, attributes) = split(p, "vector.transfer_read", props, dict);
        let loc = p.opt_loc()?;
        Ok(Operation { name: Str::Borrowed("vector.transfer_read"), operands, properties, attributes, ty: FunctionType { inputs, results: vec![vector_ty] }, loc, ..Operation::default() })
    }

    fn print_read<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
        let [1, n, 1, m @ (0 | 1)] = hand::sizes(op)?[..] else { return None };
        let ([source, rest @ ..], [source_ty, ..], [vector_ty]) = (op.operands.as_slice(), op.ty.inputs.as_slice(), op.ty.results.as_slice()) else { return None };
        let (indices, padding, mask) = (rest.get(..n)?, *rest.get(n)?, rest.get(n + 1..n + 1 + m)?);
        let attrs = transfer_shown(p, op, source_ty, vector_ty)?;
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            p.value(*source)?;
            p.write_char('[')?;
            p.values(indices, ", ")?;
            p.write_str("], ")?;
            p.value(padding)?;
            for v in mask {
                p.write_str(", ")?;
                p.value(*v)?;
            }
            p.attr_dict("", &attrs, &[])?;
            write!(p, " : {source_ty}, {vector_ty}")?;
            p.loc(&op.loc)
        })())
    }

    /// `vector.transfer_write %v, %dst[%i, %j][, %mask] {..} : vector<..>, memref<..>`
    fn parse_write<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
        let value = p.value()?;
        p.expect(",")?;
        let dest = p.value()?;
        p.expect("[")?;
        let indices = p.list("]", |p| p.value())?;
        let mask = if p.eat(",") { Some(p.value()?) } else { None };
        let mut dict = p.opt_dict()?;
        p.expect(":")?;
        let vector_ty = p.ty()?;
        p.expect(",")?;
        let dest_ty = p.ty()?;
        let map = transfer_props(p, &mut dict, &dest_ty, &vector_ty)?;
        let mut inputs = vec![vector_ty.clone(), dest_ty.clone()];
        inputs.extend(indices.iter().map(|_| Type::Index));
        let mut operands = vec![value, dest];
        operands.extend(&indices);
        if let Some(m) = mask {
            let Some(t) = mask_type(&vector_ty, &map) else { return p.err("a mask type") };
            operands.push(m);
            inputs.push(t);
        }
        let results = match dest_ty.shaped() {
            Some(Shaped { kind: ShapedKind::Tensor, .. }) => vec![dest_ty],
            _ => Vec::new(),
        };
        let props = vec![segments(&[1, 1, indices.len(), usize::from(mask.is_some())])];
        let (properties, attributes) = split(p, "vector.transfer_write", props, dict);
        let loc = p.opt_loc()?;
        Ok(Operation { name: Str::Borrowed("vector.transfer_write"), operands, properties, attributes, ty: FunctionType { inputs, results }, loc, ..Operation::default() })
    }

    fn print_write<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
        let [1, 1, n, m @ (0 | 1)] = hand::sizes(op)?[..] else { return None };
        let ([value, dest, rest @ ..], [vector_ty, dest_ty, ..]) = (op.operands.as_slice(), op.ty.inputs.as_slice()) else { return None };
        let (indices, mask) = (rest.get(..n)?, rest.get(n..n + m)?);
        let attrs = transfer_shown(p, op, dest_ty, vector_ty)?;
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            p.value(*value)?;
            p.write_str(", ")?;
            p.value(*dest)?;
            p.write_char('[')?;
            p.values(indices, ", ")?;
            p.write_char(']')?;
            for v in mask {
                p.write_str(", ")?;
                p.value(*v)?;
            }
            p.attr_dict("", &attrs, &[])?;
            write!(p, " : {vector_ty}, {dest_ty}")?;
            p.loc(&op.loc)
        })())
    }

    const TRAIT: [&str; 4] = ["fastmath", "indexing_maps", "iterator_types", "kind"];

    /// `vector.contract {indexing_maps = [..], iterator_types = ["parallel"], kind = ..} %a, %b, %c
    /// {..} : ta, tb into tc`
    fn parse_contract<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
        let mut dict = match p.at(b'{') {
            true => p.dict()?,
            // the dictionary by its alias
            false => {
                let at = p.attr()?;
                let text = match &at {
                    Attribute::Extended { ext, .. } if ext.body.is_none() => p.alias(&ext.name).map(String::from),
                    _ => None,
                };
                match text.and_then(|t| crate::parse::Parser::<'_, '_, crate::parse::NoOps>::read(&t, |q| q.attr()).ok().map(|a| a.owned())) {
                    Some(Attribute::Dict(d)) => d,
                    _ => return p.err("expected an attribute dictionary"),
                }
            }
        };
        for a in &mut dict {
            // one written as an alias (`iterator_types = #iterator_types1`): the array it names
            if a.name == "iterator_types"
                && let Some(Attribute::Extended { ext, .. }) = &a.value
                && ext.body.is_none()
                && let Some(Attribute::Array(xs)) = p.alias(&ext.name).and_then(|t| crate::parse::Parser::<'_, '_, crate::parse::NoOps>::read(t, |q| q.attr()).ok().map(|a| a.owned()))
            {
                a.value = Some(Attribute::Array(xs));
            }
            if a.name == "iterator_types"
                && let Some(Attribute::Array(xs)) = &mut a.value
            {
                for x in xs.iter_mut() {
                    if let Some(s) = hand::str_of(x) {
                        *x = Attribute::dialect_with("vector.iterator_type", s);
                    }
                }
            }
        }
        let operands = hand::values(p)?;
        if operands.len() != 3 {
            return p.err("expected three operands");
        }
        dict.extend(p.opt_dict()?);
        p.expect(":")?;
        // (MLIR reads a list of types and takes the first two)
        let mut types = p.types()?.into_iter();
        let (Some(lhs), Some(rhs)) = (types.next(), types.next()) else { return p.err("expected `,`") };
        p.expect_lit("into")?;
        let result = p.ty()?;
        let (properties, attributes) = split(p, "vector.contract", Vec::new(), dict);
        let loc = p.opt_loc()?;
        Ok(Operation { name: Str::Borrowed("vector.contract"), operands, properties, attributes, ty: FunctionType { inputs: vec![lhs, rhs, result.clone()], results: vec![result] }, loc, ..Operation::default() })
    }

    fn print_contract<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
        let ([a, b, c], [lhs, rhs, _], [result]) = (op.operands.as_slice(), op.ty.inputs.as_slice(), op.ty.results.as_slice()) else { return None };
        let mut traits: Vec<NamedAttr<'_>> = visible(op, &[]).into_iter().filter(|a| TRAIT.contains(&&*a.name)).collect();
        traits.retain(|a| !(a.name == "fastmath" && a.value.as_ref().and_then(|v| v.case_of("arith.fastmath")) == Some("none")));
        for t in &mut traits {
            if t.name == "iterator_types"
                && let Some(Attribute::Array(xs)) = &mut t.value
            {
                for x in xs.iter_mut() {
                    *x = Attribute::str(x.case_of("vector.iterator_type")?);
                }
            }
        }
        let rest = visible(op, &TRAIT);
        Some((|| {
            p.op_name(&op.name)?;
            p.write_str(" {")?;
            for (i, t) in traits.iter().enumerate() {
                write!(p, "{}{t}", if i > 0 { ", " } else { "" })?;
            }
            p.write_str("} ")?;
            p.values(&[*a, *b, *c], ", ")?;
            p.attr_dict("", &rest, &[])?;
            write!(p, " : {lhs}, {rhs} into {result}")?;
            p.loc(&op.loc)
        })())
    }

    /// `vector.outerproduct %a, %b[, %acc {..}] : ta, tb`
    fn parse_outer<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
        let operands = hand::values(p)?;
        if !(2..=3).contains(&operands.len()) {
            return p.err("expected two or three operands");
        }
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let lhs = p.ty()?;
        p.expect(",")?;
        let rhs = p.ty()?;
        let Some(l) = lhs.shaped().filter(|s| s.kind == ShapedKind::Vector) else { return p.err("expected vector type for operand #1") };
        let result = match rhs.shaped().and_then(|s| s.shape.as_ref()) {
            Some(r) => vector_of(l.shape.clone().unwrap_or_default().into_iter().chain(r.iter().cloned()).collect(), (*l.elem).clone()),
            None => lhs.clone(),
        };
        let mut inputs = vec![lhs, rhs];
        if operands.len() == 3 {
            inputs.push(result.clone());
        }
        let (properties, attributes) = split(p, "vector.outerproduct", Vec::new(), dict);
        let loc = p.opt_loc()?;
        Ok(Operation { name: Str::Borrowed("vector.outerproduct"), operands, properties, attributes, ty: FunctionType { inputs, results: vec![result] }, loc, ..Operation::default() })
    }

    fn print_outer<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
        let [lhs, rhs, ..] = op.ty.inputs.as_slice() else { return None };
        if !(2..=3).contains(&op.operands.len()) {
            return None;
        }
        let attrs = visible(op, &[]);
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            p.values(&op.operands, ", ")?;
            if op.operands.len() == 3 {
                p.attr_dict("", &attrs, &[])?;
            }
            write!(p, " : {lhs}, {rhs}")?;
            p.loc(&op.loc)
        })())
    }

    /// `vector.mask %m[, %pass] { op } : mask -> results`, the `vector.yield` of the op's
    /// results left out
    fn parse_mask<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
        let mask = p.value()?;
        let passthru = if p.eat(",") { Some(p.value()?) } else { None };
        let region = p.region()?;
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let mask_ty = p.ty()?;
        let results = if p.eat("->") { hand::result_types(p)? } else { Vec::new() };
        // `{ }`: one block, its terminator implicit
        p.ensure_block(region, "bb0");
        {
            let (ir, seg) = p.ir_mut();
            if let Some(&b) = ir.blocks(region).first() {
                // the results of the masked op have no names in the text
                let unnamed: Vec<_> = ir.node(b).ops.last().map(|o| o.results.clone()).unwrap_or_default();
                if unnamed.first().is_some_and(|v| ir.names.spelling(*v).is_none()) {
                    let head = ir.names.head(seg, alloc::format!("__mask{}", unnamed[0].raw()));
                    let pack = unnamed.len() > 1;
                    for (i, v) in unnamed.iter().enumerate() {
                        ir.names.name(*v, Some(crate::Name { head, index: pack.then_some(i as u32) }));
                    }
                }
                let node = ir.node_mut(b);
                let ends = node.ops.last().is_some_and(|o| o.name == "vector.yield");
                if !ends {
                    let (operands, inputs) = node.ops.last().map_or((Vec::new(), Vec::new()), |o| (o.results.clone(), o.ty.results.clone()));
                    node.ops.push(Operation { name: Str::Borrowed("vector.yield"), operands, ty: FunctionType { inputs, results: Vec::new() }, ..Operation::default() });
                }
            }
        }
        let mut operands = vec![mask];
        let mut inputs = vec![mask_ty];
        if let Some(v) = passthru {
            operands.push(v);
            inputs.push(results.first().cloned().unwrap_or(Type::I1));
        }
        let (properties, attributes) = split(p, "vector.mask", Vec::new(), dict);
        let loc = p.opt_loc()?;
        Ok(Operation { name: Str::Borrowed("vector.mask"), operands, properties, attributes, regions: vec![region], ty: FunctionType { inputs, results }, loc, ..Operation::default() })
    }

    fn print_mask<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
        let ([region], [mask, pass @ ..], [mask_ty, ..]) = (op.regions.as_slice(), op.operands.as_slice(), op.ty.inputs.as_slice()) else { return None };
        if pass.len() > 1 {
            return None;
        }
        let [b] = p.blocks_of(*region)[..] else { return None };
        let ops = p.ops_of(b);
        let inner = match ops.as_slice() {
            [y] if y.name == "vector.yield" => y.clone(),
            [o, y] if y.name == "vector.yield" && y.operands == o.results && y.attributes.is_empty() => o.clone(),
            _ => return None,
        };
        let attrs = visible(op, &[]);
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            p.value(*mask)?;
            for v in pass {
                p.write_str(", ")?;
                p.value(*v)?;
            }
            p.write_str(" { ")?;
            p.op_body(&inner)?;
            p.write_str(" }")?;
            p.attr_dict("", &attrs, &[])?;
            write!(p, " : {mask_ty}")?;
            if !op.ty.results.is_empty() {
                p.write_str(" -> ")?;
                hand::write_results(p, &op.ty.results)?;
            }
            p.loc(&op.loc)
        })())
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// The ops of the dialect read and written by hand
pub(crate) fn hand_templates() -> alloc::vec::Vec<crate::Template> {
    by_hand::templates()
}
