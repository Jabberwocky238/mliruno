#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from affine_ops.rs ----

pub(super) fn body_of(attr: &Attribute<'_>, kind: &str, alias: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let text = match attr {
        Attribute::Builtin { name, body, .. } if name == kind => String::from(&**body),
        Attribute::Extended { ext, .. } if ext.body.is_none() && ext.params.is_empty() => alias(&ext.name)?.strip_prefix(kind).map(String::from)?,
        _ => return None,
    };
    Some(String::from(text.strip_prefix('<')?.strip_suffix('>')?))
}

#[inline]
pub(crate) fn map_body(attr: &Attribute<'_>, alias: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    body_of(attr, "affine_map", alias)
}

pub(super) fn dims_of(attr: &Attribute<'_>, alias: &dyn Fn(&str) -> Option<String>, operands: usize) -> Option<usize> {
    let body = map_body(attr, alias)?;
    let map = Map::try_from(body.as_str()).ok()?;
    let syms = map.syms.as_ref().map_or(0, Vec::len);
    (map.dims.len() + syms == operands).then_some(map.dims.len())
}

pub(super) fn write_call(p: &mut Printer<'_, '_>, map: &Attribute<'_>, operands: &[ValueId], dims: usize) -> fmt::Result {
    write!(p, " {map}(")?;
    p.values(&operands[..dims], ", ")?;
    p.write_char(')')?;
    let syms = &operands[dims..];
    if syms.is_empty() {
        return Ok(());
    }
    p.write_char('[')?;
    p.values(syms, ", ")?;
    p.write_char(']')
}

pub(super) fn read_call<'a>(p: &mut Parser<'a, '_>) -> R<Vec<ValueId>> {
    let mut out = Vec::new();
    p.expect("(")?;
    while !p.eat(")") {
        out.push(p.value()?);
        p.eat(",");
    }
    if p.eat("[") {
        while !p.eat("]") {
            out.push(p.value()?);
            p.eat(",");
        }
    }
    Ok(out)
}

pub(super) mod indices {
    use super::{Attribute, Extended, Map, Printer, Str, ValueId, format};
    use alloc::string::String;
    use alloc::vec::Vec;

    pub fn read(text: &str) -> Option<(String, Vec<String>)> {
        let (mut dims, mut syms, mut out) = (Vec::<String>::new(), Vec::<String>::new(), String::new());
        let b = text.as_bytes();
        let mut i = 0;
        let slot = |list: &mut Vec<String>, name: &str| {
            list.iter().position(|n| n == name).unwrap_or_else(|| {
                list.push(String::from(name));
                list.len() - 1
            })
        };
        while i < b.len() {
            let symbol = text[i..].starts_with("symbol(%");
            if b[i] != b'%' && !symbol {
                out.push(char::from(b[i]));
                i += 1;
                continue;
            }
            if symbol {
                i += "symbol(".len();
            }
            let start = i;
            i += 1;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || matches!(b[i], b'_' | b'$' | b'.' | b'#')) {
                i += 1;
            }
            let name = &text[start..i];
            if symbol {
                if b.get(i) != Some(&b')') {
                    return None;
                }
                i += 1;
                out.push_str(&format!("s{}", slot(&mut syms, name)));
            } else {
                out.push_str(&format!("d{}", slot(&mut dims, name)));
            }
        }
        let names = |list: &[String], c: char| (0..list.len()).map(|k| format!("{c}{k}")).collect::<Vec<_>>().join(", ");
        let body = match syms.is_empty() {
            true => format!("({}) -> ({out})", names(&dims, 'd')),
            false => format!("({})[{}] -> ({out})", names(&dims, 'd'), names(&syms, 's')),
        };
        Map::try_from(body.as_str()).ok()?;
        dims.extend(syms);
        Some((body, dims))
    }

    pub fn attr<'a>(body: &str, named: Option<String>) -> Attribute<'a> {
        match named {
            Some(name) => Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Owned(name), body: None, params: Vec::new() }), ty: None },
            None => Attribute::Builtin { name: Str::Borrowed("affine_map"), body: Str::Owned(format!("<{body}>")), ty: None },
        }
    }

    #[inline]
    pub fn args(map: &Map<'_>, values: &[String]) -> Vec<(String, String)> {
        let dims = map.dims.iter().map(|d| (String::from(*d), false));
        let syms = map.syms.iter().flatten().map(|s| (String::from(*s), true));
        dims.chain(syms).zip(values).map(|((name, symbol), v)| (name, if symbol { format!("symbol({v})") } else { v.clone() })).collect()
    }

    #[inline]
    pub fn write(map: &Map<'_>, values: &[String]) -> String {
        let args = args(map, values);
        let args: Vec<(&str, &str)> = args.iter().map(|(n, v)| (n.as_str(), v.as_str())).collect();
        map.results.iter().map(|e| format!("{}", e.show(&args))).collect::<Vec<_>>().join(", ")
    }

    #[inline]
    pub fn texts(p: &Printer<'_, '_>, values: &[ValueId]) -> Vec<String> {
        values.iter().map(|v| p.value_text(*v)).collect()
    }
}

pub(super) mod bound {
    use super::{indices, map_body, Attribute, Map, Printer, ValueId};
    use crate::affine_expr::Expr;
    use alloc::format;
    use alloc::string::String;
    use alloc::vec::Vec;
    use core::fmt::Write;

    pub fn write(p: &Printer<'_, '_>, map: &Attribute<'_>, operands: &[ValueId], pick: &str, alias: &dyn Fn(&str) -> Option<String>) -> Option<String> {
        let body = map_body(map, alias)?;
        let m = Map::try_from(body.as_str()).ok()?;
        let syms = m.syms.as_ref().map_or(0, Vec::len);
        if m.dims.len() + syms != operands.len() {
            return None;
        }
        match (&*m.results, m.dims.len(), syms) {
            ([Expr::Const(c)], 0, 0) => Some(format!("{c}")),
            ([Expr::Id(d)], 1, 0) if *d == m.dims[0] => Some(p.value_text(operands[0])),
            (results, dims, _) => {
                let mut out = String::new();
                if results.len() > 1 {
                    let _ = write!(out, "{pick} ");
                }
                let _ = write!(out, "{map}");
                let _ = write!(out, "({})", list(p, &operands[..dims]));
                if syms > 0 {
                    let _ = write!(out, "[{}]", list(p, &operands[dims..]));
                }
                Some(out)
            }
        }
    }

    #[inline]
    fn list(p: &Printer<'_, '_>, vs: &[ValueId]) -> String {
        vs.iter().map(|v| p.value_text(*v)).collect::<Vec<_>>().join(", ")
    }

    #[inline]
    pub fn put(p: &mut Printer<'_, '_>, text: &str) -> core::fmt::Result {
        p.write_str(text)
    }

    #[inline]
    pub fn of_constant<'a>(c: i64, named: &dyn Fn(&str) -> Option<String>) -> Attribute<'a> {
        let body = format!("() -> ({c})");
        indices::attr(&body, named(&format!("affine_map<{body}>")))
    }

    #[inline]
    pub fn of_operand<'a>(named: &dyn Fn(&str) -> Option<String>) -> Attribute<'a> {
        let body = String::from("(d0) -> (d0)");
        indices::attr(&body, named(&format!("affine_map<{body}>")))
    }
}

pub(super) fn read_bound<'a>(p: &mut Parser<'a, '_>, prefix: &str) -> R<(Attribute<'static>, Vec<ValueId>)> {
    let prefixed = p.eat_kw(prefix);
    if p.at(b'%') {
        let v = p.value()?;
        let named = |t: &str| p.alias_named(t).map(String::from);
        return Ok((bound::of_operand(&named), alloc::vec![v]));
    }
    if p.at(b'#') || p.rest().starts_with("affine_map") {
        let map = p.attr()?;
        let text = match &map {
            Attribute::Extended { ext, .. } if ext.body.is_none() => p.alias(&ext.name).map(String::from),
            a => Some(format!("{a}")),
        };
        let results = text.and_then(|t| AffineMap::parse(t.strip_prefix("affine_map").unwrap_or(&t))).map_or(1, |m| m.results.len());
        if results > 1 && !prefixed {
            return p.err(format!("affine.for: a bound map with multiple results requires `{prefix}`"));
        }
        p.ws();
        let operands = if p.rest().starts_with('(') { read_call(p)? } else { Vec::new() };
        return Ok((Content::convert(&map).or_else(|e| p.err(e.0))?, operands));
    }
    let c = p.attr()?.int().or_else(|e| p.err(e.0))?;
    let named = |t: &str| p.alias_named(t).map(String::from);
    Ok((bound::of_constant(i64::try_from(c).unwrap_or_default(), &named), Vec::new()))
}

pub(super) const ATOMIC_RMW_KINDS: [&str; 16] = [
    "addf", "addi", "andi", "assign", "maximumf", "maxnumf", "maxs", "maxu", "minimumf", "minnumf", "mins", "minu", "mulf", "muli", "ori", "xori",
];

pub(super) fn groups_of(attr: &Attribute<'_>, n: usize) -> Option<Vec<usize>> {
    let Attribute::Builtin { name, body, ty: Some(t) } = attr else { return None };
    let Some(Shaped { shape: Some(dims), .. }) = t.shaped() else { return None };
    if name != "dense" || dims.as_slice() != [Dim::Static(i64::try_from(n).ok()?)] {
        return None;
    }
    let inner = body.strip_prefix('<')?.strip_suffix('>')?;
    let groups: Vec<usize> = match inner.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
        Some(list) => list.split(',').map(|x| x.trim().parse().ok()).collect::<Option<_>>()?,
        None => alloc::vec![inner.trim().parse().ok()?; n],
    };
    (groups.len() == n && groups.iter().all(|&g| g > 0)).then_some(groups)
}

pub(super) fn groups_attr<'a>(groups: &[usize]) -> Attribute<'a> {
    let shape = alloc::vec![Dim::Static(i64::try_from(groups.len()).unwrap_or_default())];
    let elem = Type::Integer { signedness: Signedness::Signless, width: 32 };
    let ty = Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::Tensor, shape: Some(shape), elem: alloc::boxed::Box::new(elem), extras: Vec::new() }));
    let body = match groups {
        [first, rest @ ..] if rest.iter().all(|g| g == first) => format!("<{first}>"),
        _ => format!("<[{}]>", groups.iter().map(|g| format!("{g}")).collect::<Vec<_>>().join(", ")),
    };
    Attribute::Builtin { name: Str::Borrowed("dense"), body: Str::Owned(body), ty: Some(*alloc::boxed::Box::new(ty)) }
}

pub(super) fn read_names(p: &mut Parser<'_, '_>) -> R<Vec<String>> {
    p.expect("(")?;
    let mut out = Vec::new();
    while !p.eat(")") {
        let word = match p.at(b'%') {
            true => String::from(p.sigil('%')?),
            false => format!("{}", p.attr()?.int().or_else(|e| p.err(e.0))?),
        };
        out.push(word);
        p.eat(",");
    }
    Ok(out)
}

pub(super) fn read_bounds<'a>(p: &mut Parser<'a, '_>) -> R<(Attribute<'static>, Vec<ValueId>, Vec<usize>)> {
    p.ws();
    let group = p.group()?;
    let inner = group.get(1..group.len() - 1).unwrap_or_default();
    let (mut flat, mut groups) = (Vec::new(), Vec::new());
    for item in top_level(inner) {
        let item = item.trim();
        match item.strip_prefix("min(").or_else(|| item.strip_prefix("max(")).and_then(|r| r.strip_suffix(')')) {
            Some(list) => {
                let exprs = top_level(list);
                groups.push(exprs.len());
                flat.extend(exprs.into_iter().map(str::trim));
            }
            None => {
                groups.push(1);
                flat.push(item);
            }
        }
    }
    let Some((body, names)) = indices::read(&flat.join(", ")) else { return p.err("affine.parallel: a bound list") };
    let named = p.alias_named(&format!("affine_map<{body}>")).map(String::from);
    let mut values = Vec::new();
    for n in &names {
        match p.value_named(n) {
            Some(v) => values.push(v),
            None => return p.err("affine.parallel: a bound operand"),
        }
    }
    Ok((indices::attr(&body, named), values, groups))
}

pub(super) fn top_level(text: &str) -> Vec<&str> {
    let (mut parts, mut depth, mut start) = (Vec::new(), 0usize, 0);
    for (i, c) in text.char_indices() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(&text[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&text[start..]);
    parts
}

pub(super) fn grouped(map: &Map<'_>, values: &[String], groups: &[usize], word: &str) -> String {
    let args = indices::args(map, values);
    let args: Vec<(&str, &str)> = args.iter().map(|(n, v)| (n.as_str(), v.as_str())).collect();
    let mut exprs = map.results.iter().map(|e| format!("{}", e.show(&args)));
    let parts: Vec<String> = groups
        .iter()
        .map(|&n| {
            let these: Vec<String> = exprs.by_ref().take(n).collect();
            if n == 1 { these.concat() } else { format!("{word}({})", these.join(", ")) }
        })
        .collect();
    parts.join(", ")
}

/// The affine ops of a custom form of MLIR's C++ over their generated structs: subscripted
/// memory ops, prefetch and DMA, and index (de)linearization
pub mod by_hand {
    use super::{indices, map_body, Map};
    use crate::affine;
    use crate::common::{Attribute, FunctionType, NamedAttr, Operation, Str, Template, Type};
    use crate::dialects::hand::{self, by_hand, named, prop, split, visible};
    use crate::parse::{Parser, R};
    use crate::print::{Printer, Sep};
    use crate::ValueId;
    use alloc::format;
    use alloc::string::String;
    use alloc::vec;
    use alloc::vec::Vec;
    use core::fmt::{self, Write};

    pub fn templates() -> Vec<Template> {
        vec![
            by_hand(affine::AffineVectorLoadOp::template(), parse_vector_load, print_vector_load),
            by_hand(affine::AffineVectorStoreOp::template(), parse_vector_store, print_vector_store),
            by_hand(affine::AffinePrefetchOp::template(), parse_prefetch, print_prefetch),
            by_hand(affine::AffineDmaStartOp::template(), parse_dma_start, print_dma_start),
            by_hand(affine::AffineDmaWaitOp::template(), parse_dma_wait, print_dma_wait),
            by_hand(affine::AffineDelinearizeIndexOp::template(), parse_delinearize, print_delinearize),
            by_hand(affine::AffineLinearizeIndexOp::template(), parse_linearize, print_linearize),
        ]
    }

    /// `%m[%i + 1, %j]`: the memref, the map of the subscript and its operands
    fn read_sub<'a>(p: &mut Parser<'a, '_>) -> R<(ValueId, Attribute<'a>, Vec<ValueId>)> {
        let memref = p.value()?;
        let list = p.group()?;
        let inner = list.get(1..list.len() - 1).unwrap_or_default();
        let Some((body, names)) = indices::read(inner) else { return p.err("affine index list") };
        let named = p.alias_named(&format!("affine_map<{body}>")).map(String::from);
        let map = indices::attr(&body, named);
        let mut operands = Vec::new();
        for n in &names {
            match p.value_named(n) {
                Some(v) => operands.push(v),
                None => return p.err("affine index list: an operand"),
            }
        }
        Ok((memref, map, operands))
    }

    /// `[%i + 1, %j]` of `map` over `operands`, where it reads back the same
    fn write_sub(p: &Printer<'_, '_>, map: &Attribute<'_>, operands: &[ValueId]) -> Option<String> {
        let body = {
            let alias = |n: &str| p.alias(n).map(String::from);
            map_body(map, &alias)?
        };
        let m = Map::try_from(body.as_str()).ok()?;
        if m.dims.len() + m.syms.as_ref().map_or(0, Vec::len) != operands.len() {
            return None;
        }
        let texts = indices::texts(p, operands);
        let list = indices::write(&m, &texts);
        (indices::read(&list) == Some((body, texts))).then(|| format!("[{list}]"))
    }

    fn finish<'a>(p: &mut Parser<'a, '_>, name: &'static str, operands: Vec<ValueId>, props: Vec<NamedAttr<'a>>, dict: Vec<NamedAttr<'a>>, ty: FunctionType<'a>) -> R<Operation<'a>> {
        let (properties, attributes) = split(p, name, props, dict);
        let loc = p.opt_loc()?;
        Ok(Operation { name: name.into(), operands, properties, attributes, ty, loc, ..Operation::default() })
    }

    fn parse_vector_load<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        let (memref, map, idx) = read_sub(p)?;
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        p.expect(",")?;
        let vector = p.ty()?;
        let mut inputs = vec![memref_ty];
        inputs.extend(idx.iter().map(|_| Type::Index));
        let mut operands = vec![memref];
        operands.extend(idx);
        finish(p, "affine.vector_load", operands, vec![named("map", map)], dict, FunctionType { inputs, results: vec![vector] })
    }

    fn print_vector_load(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
        let ([memref, idx @ ..], [memref_ty, ..], [vector]) = (op.operands.as_slice(), op.ty.inputs.as_slice(), op.ty.results.as_slice()) else { return None };
        let sub = write_sub(p, prop(op, "map")?, idx)?;
        let attrs = visible(op, &["map"]);
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            p.value(*memref)?;
            p.write_str(&sub)?;
            p.attr_dict("", &attrs, &[])?;
            write!(p, " : {memref_ty}, {vector}")?;
            p.loc(&op.loc)
        })())
    }

    fn parse_vector_store<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        let value = p.value()?;
        p.expect(",")?;
        let (memref, map, idx) = read_sub(p)?;
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        p.expect(",")?;
        let vector = p.ty()?;
        let mut inputs = vec![vector, memref_ty];
        inputs.extend(idx.iter().map(|_| Type::Index));
        let mut operands = vec![value, memref];
        operands.extend(idx);
        finish(p, "affine.vector_store", operands, vec![named("map", map)], dict, FunctionType { inputs, results: Vec::new() })
    }

    fn print_vector_store(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
        let ([value, memref, idx @ ..], [vector, memref_ty, ..]) = (op.operands.as_slice(), op.ty.inputs.as_slice()) else { return None };
        let sub = write_sub(p, prop(op, "map")?, idx)?;
        let attrs = visible(op, &["map"]);
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            p.value(*value)?;
            p.write_str(", ")?;
            p.value(*memref)?;
            p.write_str(&sub)?;
            p.attr_dict("", &attrs, &[])?;
            write!(p, " : {memref_ty}, {vector}")?;
            p.loc(&op.loc)
        })())
    }

    /// `affine.prefetch %m[%i], read, locality<3>, data : memref<..>`
    fn parse_prefetch<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        let (memref, map, idx) = read_sub(p)?;
        p.expect(",")?;
        let write = match p.ident()? {
            "read" => false,
            "write" => true,
            _ => return p.err("rw specifier has to be 'read' or 'write'"),
        };
        p.expect(",")?;
        p.expect_lit("locality")?;
        p.expect("<")?;
        let locality: i64 = p.number()?;
        p.expect(">")?;
        p.expect(",")?;
        let data = match p.ident()? {
            "data" => true,
            "instr" => false,
            _ => return p.err("cache type has to be 'data' or 'instr'"),
        };
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        let props = vec![named("isDataCache", Attribute::Bool(data)), named("isWrite", Attribute::Bool(write)), named("localityHint", Attribute::i32(locality)), named("map", map)];
        let mut inputs = vec![memref_ty];
        inputs.extend(idx.iter().map(|_| Type::Index));
        let mut operands = vec![memref];
        operands.extend(idx);
        finish(p, "affine.prefetch", operands, props, dict, FunctionType { inputs, results: Vec::new() })
    }

    fn print_prefetch(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
        let ([memref, idx @ ..], [memref_ty, ..]) = (op.operands.as_slice(), op.ty.inputs.as_slice()) else { return None };
        let sub = write_sub(p, prop(op, "map")?, idx)?;
        let write = matches!(prop(op, "isWrite")?, Attribute::Bool(true));
        let data = matches!(prop(op, "isDataCache")?, Attribute::Bool(true));
        let locality = prop(op, "localityHint")?.int().ok()?;
        let attrs = visible(op, &["map", "isWrite", "isDataCache", "localityHint"]);
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            p.value(*memref)?;
            write!(p, "{sub}, {}, locality<{locality}>, {}", if write { "write" } else { "read" }, if data { "data" } else { "instr" })?;
            p.attr_dict("", &attrs, &[])?;
            write!(p, " : {memref_ty}")?;
            p.loc(&op.loc)
        })())
    }

    /// The number of operands of `map`
    fn arity(p: &Printer<'_, '_>, map: &Attribute<'_>) -> Option<usize> {
        let alias = |n: &str| p.alias(n).map(String::from);
        let body = map_body(map, &alias)?;
        let m = Map::try_from(body.as_str()).ok()?;
        Some(m.dims.len() + m.syms.as_ref().map_or(0, Vec::len))
    }

    /// `affine.dma_start %src[..], %dst[..], %tag[..], %n[, %stride, %per] : src, dst, tag`
    fn parse_dma_start<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        let mut subs = Vec::new();
        for _ in 0..3 {
            subs.push(read_sub(p)?);
            p.expect(",")?;
        }
        let rest = hand::values(p)?;
        if rest.len() != 1 && rest.len() != 3 {
            return p.err("expected the number of elements, and a stride and the elements per stride or neither");
        }
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let tys = hand::types(p)?;
        if tys.len() != 3 {
            return p.err("expected three types");
        }
        let (mut operands, mut inputs, mut props) = (Vec::new(), Vec::new(), Vec::new());
        for ((memref, map, idx), (t, key)) in subs.into_iter().zip(tys.into_iter().zip(["src_map", "dst_map", "tag_map"])) {
            operands.push(memref);
            inputs.push(t);
            inputs.extend(idx.iter().map(|_| Type::Index));
            operands.extend(idx);
            props.push(named(key, map));
        }
        inputs.extend(rest.iter().map(|_| Type::Index));
        operands.extend(rest);
        finish(p, "affine.dma_start", operands, props, dict, FunctionType { inputs, results: Vec::new() })
    }

    fn print_dma_start(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
        let maps = [prop(op, "src_map")?, prop(op, "dst_map")?, prop(op, "tag_map")?];
        let (mut at, mut parts, mut tys) = (0, Vec::new(), Vec::new());
        for m in maps {
            let n = arity(p, m)?;
            let memref = *op.operands.get(at)?;
            tys.push(op.ty.inputs.get(at)?.clone());
            let sub = write_sub(p, m, op.operands.get(at + 1..at + 1 + n)?)?;
            parts.push((memref, sub));
            at += 1 + n;
        }
        let rest = op.operands.get(at..)?;
        if rest.len() != 1 && rest.len() != 3 {
            return None;
        }
        let attrs = visible(op, &["src_map", "dst_map", "tag_map"]);
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            for (memref, sub) in &parts {
                p.value(*memref)?;
                write!(p, "{sub}, ")?;
            }
            p.values(rest, ", ")?;
            p.attr_dict("", &attrs, &[])?;
            write!(p, " : {}", Sep(&tys, ", "))?;
            p.loc(&op.loc)
        })())
    }

    /// `affine.dma_wait %tag[%i], %n : memref<..>`
    fn parse_dma_wait<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        let (tag, map, idx) = read_sub(p)?;
        p.expect(",")?;
        let n = p.value()?;
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let tag_ty = p.ty()?;
        let mut inputs = vec![tag_ty];
        inputs.extend(idx.iter().map(|_| Type::Index));
        inputs.push(Type::Index);
        let mut operands = vec![tag];
        operands.extend(idx);
        operands.push(n);
        finish(p, "affine.dma_wait", operands, vec![named("tag_map", map)], dict, FunctionType { inputs, results: Vec::new() })
    }

    fn print_dma_wait(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
        let map = prop(op, "tag_map")?;
        let n = arity(p, map)?;
        let ([tag, rest @ ..], [tag_ty, ..]) = (op.operands.as_slice(), op.ty.inputs.as_slice()) else { return None };
        let ([idx @ .., count], true) = (rest, rest.len() == n + 1) else { return None };
        let sub = write_sub(p, map, idx)?;
        let attrs = visible(op, &["tag_map"]);
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            p.value(*tag)?;
            write!(p, "{sub}, ")?;
            p.value(*count)?;
            p.attr_dict("", &attrs, &[])?;
            write!(p, " : {tag_ty}")?;
            p.loc(&op.loc)
        })())
    }

    /// `affine.delinearize_index %i into (4, %n) : index, index`
    fn parse_delinearize<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        let index = p.value()?;
        p.expect_lit("into")?;
        let (basis, dynamic) = hand::mixed(p, "(", ")")?;
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let results = hand::types(p)?;
        let index_ty = results.first().cloned().unwrap_or(Type::Index);
        let mut inputs = vec![index_ty];
        inputs.extend(dynamic.iter().map(|_| Type::Index));
        let mut operands = vec![index];
        operands.extend(dynamic);
        finish(p, "affine.delinearize_index", operands, vec![named("static_basis", basis)], dict, FunctionType { inputs, results })
    }

    fn print_delinearize(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
        let statics = prop(op, "static_basis")?.dense_values()?;
        let [index, dynamic @ ..] = op.operands.as_slice() else { return None };
        if statics.iter().filter(|s| **s == i64::MIN).count() != dynamic.len() || op.ty.results.is_empty() {
            return None;
        }
        let attrs = visible(op, &["static_basis"]);
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            p.value(*index)?;
            p.write_str(" into ")?;
            hand::write_mixed(p, "(", ")", &statics, dynamic)?;
            p.attr_dict("", &attrs, &[])?;
            write!(p, " : {}", Sep(&op.ty.results, ", "))?;
            p.loc(&op.loc)
        })())
    }

    /// `affine.linearize_index disjoint [%a, %b] by (4, %n) : index`
    fn parse_linearize<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        let disjoint = p.eat_kw("disjoint");
        p.expect("[")?;
        let multi = p.list("]", |p| p.value())?;
        p.expect_lit("by")?;
        let (basis, dynamic) = hand::mixed(p, "(", ")")?;
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.ty()?;
        let sizes = Attribute::DenseArray { ty: Type::int(32), values: vec![Str::Owned(format!("{}", multi.len())), Str::Owned(format!("{}", dynamic.len()))].into() };
        // unset, the unit property is `false` as MLIR keeps it
        let disjoint = match disjoint {
            true => NamedAttr { name: Str::Borrowed("disjoint"), value: None },
            false => named("disjoint", Attribute::Bool(false)),
        };
        let props = vec![disjoint, named("operandSegmentSizes", sizes), named("static_basis", basis)];
        let mut inputs: Vec<Type<'a>> = multi.iter().map(|_| ty.clone()).collect();
        inputs.extend(dynamic.iter().map(|_| Type::Index));
        let mut operands = multi;
        operands.extend(dynamic);
        finish(p, "affine.linearize_index", operands, props, dict, FunctionType { inputs, results: vec![ty] })
    }

    fn print_linearize(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
        let statics = prop(op, "static_basis")?.dense_values()?;
        let sizes = prop(op, "operandSegmentSizes")?.dense_values()?;
        let [m, d] = sizes.as_slice() else { return None };
        let (m, d) = (usize::try_from(*m).ok()?, usize::try_from(*d).ok()?);
        if m + d != op.operands.len() || statics.iter().filter(|s| **s == i64::MIN).count() != d {
            return None;
        }
        let disjoint = hand::has_prop(op, "disjoint") && !matches!(prop(op, "disjoint"), Some(Attribute::Bool(false)));
        let [ty] = op.ty.results.as_slice() else { return None };
        let attrs = visible(op, &["static_basis", "operandSegmentSizes", "disjoint"]);
        Some((|| {
            p.op_name(&op.name)?;
            p.write_str(if disjoint { " disjoint [" } else { " [" })?;
            p.values(&op.operands[..m], ", ")?;
            p.write_str("] by ")?;
            hand::write_mixed(p, "(", ")", &statics, &op.operands[m..])?;
            p.attr_dict("", &attrs, &[])?;
            write!(p, " : {ty}")?;
            p.loc(&op.loc)
        })())
    }
}
