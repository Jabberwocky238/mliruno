#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from spirv_ops.rs ----

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// `spirv.ARM.Graph @g(%a: t) -> t [attributes {..}] { .. }`: a function's syntax, its type a
/// graph type (MLIR's `GraphARMOp::parse` / `print`)
pub(super) fn parse_graph<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
    hand::parse_func_as(p, "spirv.ARM.Graph", None, &[], &mut |_| Ok(alloc::vec::Vec::new()), false)
}

/// The type of an attribute where it has one (`1 : i32`, `true`, `dense<..> : vector<..>`)
pub(super) fn attr_type<'a>(a: &Attribute<'a>) -> Option<crate::Type<'a>> {
    match a {
        Attribute::Bool(_) => Some(crate::Type::I1),
        Attribute::Int { ty, .. } => Some(ty.clone().unwrap_or(crate::Type::int(64))),
        Attribute::Float { ty, .. } => Some(ty.clone().unwrap_or(crate::Type::Float(crate::FloatKind::F64))),
        Attribute::Builtin { ty, .. } | Attribute::Extended { ty, .. } => ty.clone(),
        _ => None,
    }
}

/// An integer of no type as an `i32`
pub(super) fn i32(a: Attribute<'_>) -> Attribute<'_> {
    match a {
        Attribute::Int { lit, ty: None } => Attribute::Int { lit, ty: Some(crate::Type::int(32)) },
        a => a,
    }
}

/// The symbol name of a string attribute
pub(super) fn symbol_text(a: &Attribute<'_>) -> Option<alloc::string::String> {
    a.text().ok().map(|s| alloc::string::String::from(&*s))
}

/// ` ["Volatile|Aligned", 4]`: the memory access, and its alignment where it is aligned (`None`
/// where these are not of the custom form)
pub(super) fn memory_access_text(access: &Option<Attribute<'_>>, alignment: &Option<Attribute<'_>>) -> Option<alloc::string::String> {
    let Some(access) = access else { return alignment.is_none().then(alloc::string::String::new) };
    let Attribute::Extended { ext, .. } = access else { return None };
    let case = ext.inner()?;
    let aligned = case.split('|').any(|c| c.trim() == "Aligned");
    let mut out = alloc::format!(" [{}", Attribute::str(case));
    match alignment {
        Some(Attribute::Int { lit, .. }) if aligned => out.push_str(&alloc::format!(", {lit}")),
        None => {}
        Some(_) => return None,
    }
    out.push(']');
    Some(out)
}

/// The memory access and the alignment of `["Aligned", 4]`, nothing where there is no `[`
pub(super) fn memory_access<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Option<Attribute<'a>>, Option<Attribute<'a>>)> {
    if !p.eat("[") {
        return Ok((None, None));
    }
    let case = p.string()?;
    let mut alignment = None;
    if case.split('|').any(|c| c.trim() == "Aligned") {
        p.expect(",")?;
        alignment = Some(i32(p.attr()?));
    }
    p.expect("]")?;
    Ok((Some(Attribute::dialect_with("spirv.memory_access", case)), alignment))
}

/// The storage class and the pointee of a `!spirv.ptr<pointee, class>`
pub(super) fn pointer<'t>(t: &crate::Type<'t>) -> Option<(alloc::string::String, crate::Type<'static>)> {
    match crate::dialects::spirv::SpirvType::try_from(t).ok()? {
        crate::dialects::spirv::SpirvType::Ptr { pointee, storage } => Some((storage, *pointee)),
        _ => None,
    }
}

/// `"Function"`, then the pointer to the type: what a load or store reads
pub(super) fn class_and_pointer<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<alloc::string::String> {
    Ok(alloc::string::String::from(p.string()?))
}

/// ` bind(0, 1)` and ` built_in("..")` of the attributes, then the rest of them
pub(super) fn write_decorations<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, attrs: &[crate::NamedAttr<'_>], elide: &[&str]) -> fmt::Result {
    let get = |n: &str| attrs.iter().find(|a| a.name == n).and_then(|a| a.value.as_ref());
    let mut elided: Vec<&str> = elide.to_vec();
    if let (Some(Attribute::Int { lit: set, .. }), Some(Attribute::Int { lit: b, .. })) = (get("descriptor_set"), get("binding")) {
        write!(p, " bind({set}, {b})")?;
        elided.extend(["descriptor_set", "binding"]);
    }
    if let Some(b @ Attribute::Str { .. }) = get("built_in")
        && let Ok(text) = b.text()
    {
        write!(p, " built_in({})", Attribute::str(&text))?;
        elided.push("built_in");
    }
    p.attr_dict("", attrs, &elided)
}

/// `bind(0, 1)` or `built_in("..")`, then an attribute dictionary
pub(super) fn decorations<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Vec<crate::NamedAttr<'a>>> {
    let mut attrs = Vec::new();
    if p.eat_kw("bind") {
        p.expect("(")?;
        let set = i32(p.attr()?);
        p.expect(",")?;
        let b = i32(p.attr()?);
        p.expect(")")?;
        attrs.push(crate::NamedAttr { name: "descriptor_set".into(), value: Some(set) });
        attrs.push(crate::NamedAttr { name: "binding".into(), value: Some(b) });
    } else if p.eat_kw("built_in") {
        p.expect("(")?;
        let b = p.attr()?;
        p.expect(")")?;
        attrs.push(crate::NamedAttr { name: "built_in".into(), value: Some(b) });
    }
    attrs.extend(p.opt_dict()?);
    Ok(attrs)
}

/// The type of what `indices` pick out of `t`, nothing where they pick nothing
pub(super) fn element_at<'t>(t: &crate::Type<'t>, indices: &Attribute<'_>) -> Option<crate::Type<'static>> {
    use crate::dialects::spirv::SpirvType;
    // at least one index, each within its composite (as the C++ checks)
    let Attribute::Array(xs) = indices else { return None };
    if xs.is_empty() {
        return None;
    }
    let mut t: crate::Type<'static> = t.owned();
    for x in xs {
        let Attribute::Int { lit, .. } = x else { return None };
        let i: usize = lit.parse().ok()?;
        t = match &t {
            crate::Type::Shaped(s) if s.kind == crate::ShapedKind::Vector => {
                let within = match s.shape.as_deref() {
                    Some([crate::Dim::Static(n), ..]) => (i as u64) < *n as u64,
                    _ => true,
                };
                within.then(|| (*s.elem).clone())?
            }
            _ => match SpirvType::try_from(&t).ok()? {
                SpirvType::Struct { members: Some(ms), .. } => ms.into_iter().nth(i)?.ty,
                SpirvType::Array { len, .. } if i >= len as usize => return None,
                SpirvType::Matrix { cols, .. } if i >= cols as usize => return None,
                st => st.element()?.owned(),
            },
        };
    }
    Some(t)
}

/// The case of an enum attribute of `name`: `#spirv.execution_model<GLCompute>`
pub(super) fn case_in<'s>(a: &'s Attribute<'_>, name: &str) -> Option<&'s str> {
    match a {
        Attribute::Extended { ext, .. } if ext.name == name => ext.inner(),
        _ => None,
    }
}

/// ` control(Unroll)` but for `None`, then ` -> types`, then the region with its terminators
pub(super) fn write_structured<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, control: Option<&str>, results: &[crate::Type<'_>], body: crate::RegionId) -> fmt::Result {
    if let Some(c) = control.filter(|c| *c != "None") {
        write!(p, " control({c})")?;
    }
    if !results.is_empty() {
        write!(p, " -> {}", crate::Sep(results, ", "))?;
    }
    p.write_char(' ')?;
    p.region(body, false)
}

/// The control (`None` where it is left out), the result types and the region
pub(super) fn structured<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>, control: &str) -> R<(Attribute<'a>, Vec<crate::Type<'a>>, crate::RegionId)> {
    let case = if p.eat_kw("control") {
        p.expect("(")?;
        let c = p.ident()?;
        p.expect(")")?;
        c
    } else {
        "None"
    };
    let results = if p.eat("->") { hand::types(p)? } else { Vec::new() };
    let body = p.region()?;
    Ok((Attribute::dialect_with(control, case), results, body))
}

/// `^bb1(%x, %y : i32, f32)`, or `^bb1` for no operands
pub(super) fn write_successor<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, b: crate::BlockId, operands: &[crate::ValueId], types: &[crate::Type<'_>]) -> fmt::Result {
    p.successor(b)?;
    if !operands.is_empty() {
        p.write_char('(')?;
        p.values(operands, ", ")?;
        write!(p, " : {})", crate::Sep(types, ", "))?;
    }
    Ok(())
}

pub(super) fn successor<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(crate::BlockId, Vec<crate::ValueId>, Vec<crate::Type<'a>>)> {
    let b = p.successor()?;
    if !p.eat("(") {
        return Ok((b, Vec::new(), Vec::new()));
    }
    let vs = hand::values(p)?;
    p.expect(":")?;
    let ts = hand::types(p)?;
    p.expect(")")?;
    if vs.len() != ts.len() {
        return p.err("as many types as operands");
    }
    Ok((b, vs, ts))
}

/// The ops of two results in a struct (`parseArithmeticExtendedBinaryOp`, SPIRVOps.cpp)
pub(super) const EXTENDED: [&str; 4] = ["spirv.IAddCarry", "spirv.ISubBorrow", "spirv.SMulExtended", "spirv.UMulExtended"];

/// The text of the first member of `!spirv.struct<(t, u)>`, of two members
pub(super) fn first_member(t: &crate::Type<'_>) -> Option<alloc::string::String> {
    let crate::Type::Extended(e) = t else { return None };
    if e.name != "spirv.struct" {
        return None;
    }
    let inner = e.inner()?.trim().strip_prefix('(')?;
    let (mut depth, mut first, mut members) = (0i32, None, 1);
    for (i, c) in inner.char_indices() {
        match c {
            '<' | '(' | '[' | '{' => depth += 1,
            '>' | ']' | '}' if depth > 0 => depth -= 1,
            ')' if depth > 0 => depth -= 1,
            ',' | ')' if depth == 0 => {
                first.get_or_insert(i);
                if c == ')' {
                    break;
                }
                members += 1;
            }
            _ => {}
        }
    }
    let first = first?;
    (members == 2).then(|| inner[..first].trim().into())
}

/// `!spirv.ptr<pointee, class>`
pub(super) fn pointer_to<'a>(pointee: &crate::Type<'_>, class: &str) -> Option<crate::Type<'a>> {
    crate::parse::Parser::<'_, '_, crate::parse::NoOps>::read(&alloc::format!("!spirv.ptr<{pointee}, {class}>"), |q| q.ty()).ok().map(|t| t.owned())
}

impl<'a> From<SpirvType<'a>> for Type<'a> {
    #[inline]
    fn from(t: SpirvType<'a>) -> Self {
        let body = match t {
            SpirvType::Sampler | SpirvType::NamedBarrier => None,
            _ => Some(Str::Owned(format!("<{}>", t.parts().1))),
        };
        Type::Extended(alloc::boxed::Box::new(Extended { name: Str::Owned(format!("spirv.{}", t.parts().0)), body, params: Vec::new() }))
    }
}

/// `!spirv.<mnemonic><body>` as MLIR prints that type (`< 32 x vector<4xf32> >` as
/// `<32 x vector<4xf32>>`), `None` where it is not one this dialect reads
pub(crate) fn reprint_type(mnemonic: &str, body: &str) -> Option<String> {
    let t = Type::Extended(Box::new(Extended { name: Str::Owned(format!("spirv.{mnemonic}")), body: Some(Str::Owned(String::from(body))), params: Vec::new() }));
    let t: Type<'_> = SpirvType::try_from(&t).ok()?.into();
    Some(format!("{t}"))
}
