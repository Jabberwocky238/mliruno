#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from llvm_more_ops.rs ----

pub(super) const LINKAGES: [&str; 11] = ["private", "internal", "available_externally", "linkonce", "weak", "common", "appending", "extern_weak", "linkonce_odr", "weak_odr", "external"];

pub(super) const VISIBILITIES: [&str; 3] = ["", "hidden", "protected"];

pub(super) const UNNAMED_ADDRS: [&str; 3] = ["", "local_unnamed_addr", "unnamed_addr"];

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub fn templates() -> Vec<Template> {
    vec![
        by_hand(llvm::GlobalOp::template(), parse_global, print_global),
        by_hand(llvm::AliasOp::template(), parse_alias, print_alias),
        by_hand(llvm::ShuffleVectorOp::template(), parse_shuffle, print_shuffle),
        by_hand(llvm::DbgValueOp::template(), parse_dbg::<0>, print_dbg::<0>),
        by_hand(llvm::DbgDeclareOp::template(), parse_dbg::<1>, print_dbg::<1>),
    ]
}

/// The bytes of the string literal `lit` (its escapes undone)
pub(super) fn str_len(lit: &str) -> u64 {
    let b = lit.as_bytes();
    let (mut i, mut n) = (0, 0);
    while i < b.len() {
        i += match (b[i], b.get(i + 1)) {
            (b'\\', Some(c)) if c.is_ascii_hexdigit() => 3,
            (b'\\', Some(_)) => 2,
            _ => 1,
        };
        n += 1;
    }
    n
}

/// Whether the unit property `name` is set (not left out, not `false`)
pub(super) fn unit<'a, O: crate::Registry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, name: &str) -> bool {
    !matches!(ssa.op(op).prop(name), None | Some(Attribute::Bool(false)))
}

pub(super) fn int(a: Option<&Attribute<'_>>) -> i64 {
    a.and_then(|a| a.int().ok()).and_then(|x| i64::try_from(x).ok()).unwrap_or(0)
}

/// `llvm.mlir.global linkage? visibility? thread_local? unnamed_addr? constant? @x(value?)
/// (comdat(@c))? attr-dict (: type region?)?`
/// What `llvm.mlir.global` and `llvm.mlir.alias` write before their symbol
/// (`parseCommonGlobalAndAlias`): linkage, visibility, `thread_local`, unnamed address, and
/// `constant` where `constant` may come; their properties
pub(super) fn parse_common<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>, props: &mut Vec<crate::NamedAttr<'a>>, constant: bool) -> R<()> {
    let mut linkage = "external";
    let (mut vis, mut unnamed) = (0i64, 0i64);
    loop {
        let rest = p.rest().trim_start();
        let word = rest.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).next().unwrap_or("");
        if word.is_empty() || rest.starts_with('@') {
            break;
        }
        if LINKAGES.contains(&word) && linkage == "external" && vis == 0 && unnamed == 0 {
            linkage = p.ident()?;
        } else if let Some(i) = VISIBILITIES.iter().position(|v| *v == word).filter(|&i| i > 0) {
            p.ident()?;
            vis = i as i64;
        } else if word == "thread_local" {
            p.ident()?;
            props.push(named("thread_local_", Attribute::Unit));
        } else if let Some(i) = UNNAMED_ADDRS.iter().position(|v| *v == word).filter(|&i| i > 0) {
            p.ident()?;
            unnamed = i as i64;
        } else if word == "constant" && constant {
            p.ident()?;
            props.push(named("constant", Attribute::Unit));
        } else {
            return p.err(alloc::format!("unexpected `{word}`"));
        }
    }
    props.push(named("linkage", Attribute::dialect_with("llvm.linkage", linkage)));
    props.push(named("visibility_", Attribute::i64(vis)));
    props.push(named("unnamed_addr", Attribute::i64(unnamed)));
    Ok(())
}

/// What [`parse_common`] reads, `None` where the op's properties are not of it
pub(super) fn print_common<'a, O: crate::Registry<'a>>(op: mlircontext::OpId, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
    let ssa = p.ssa();
    let linkage = alloc::string::String::from(ssa.op(op).prop("linkage")?.case_of("llvm.linkage")?);
    let vis = VISIBILITIES.get(usize::try_from(int(ssa.op(op).prop("visibility_").as_ref())).ok()?)?;
    let unnamed = UNNAMED_ADDRS.get(usize::try_from(int(ssa.op(op).prop("unnamed_addr").as_ref())).ok()?)?;
    let thread_local = unit(ssa, op, "thread_local_");
    let name = ssa.name(op);
    Some((|| {
        p.op_name(name)?;
        write!(p, " {linkage} ")?;
        if !vis.is_empty() {
            write!(p, "{vis} ")?;
        }
        if thread_local {
            p.write_str("thread_local ")?;
        }
        if !unnamed.is_empty() {
            write!(p, "{unnamed} ")?;
        }
        Ok(())
    })())
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// `llvm.mlir.alias linkage? visibility? thread_local? unnamed_addr? @x attr-dict : type region`
pub(super) fn parse_alias<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
    let mut props = Vec::new();
    parse_common(p, &mut props, false)?;
    let sym = p.sym_name()?;
    let dict = p.opt_dict()?;
    p.expect(":")?;
    let ty = p.ty()?;
    let region = p.region()?;
    props.push(named("sym_name", Attribute::Str { lit: Str::Owned(sym), ty: None }));
    props.push(named("alias_type", Attribute::Type(ty)));
    let (properties, attributes) = split(p, "llvm.mlir.alias", props, dict);
    let loc = p.opt_loc()?;
    Ok(Operation { name: "llvm.mlir.alias".into(), properties, attributes, regions: vec![region], loc, ..Operation::default() })
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn print_alias<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
    let sym = str_of(prop(op, "sym_name")?)?;
    let Attribute::Type(ty) = prop(op, "alias_type")? else { return None };
    let [region] = op.regions.as_slice() else { return None };
    if !op.operands.is_empty() || !op.ty.results.is_empty() {
        return None;
    }
    let attrs = visible(op, &["sym_name", "alias_type", "linkage", "unnamed_addr", "thread_local_", "visibility_"]);
    if let Err(e) = print_common(op, p)? {
        return Some(Err(e));
    }
    Some((|| {
        p.sym_name(sym)?;
        p.attr_dict("", &attrs, &[])?;
        write!(p, " : {ty} ")?;
        p.region(*region, false)?;
        p.loc(&op.loc)
    })())
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn parse_global<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
    let mut props = Vec::new();
    parse_common(p, &mut props, true)?;
    let sym = p.sym_name()?;
    p.expect("(")?;
    let value = if p.eat(")") {
        None
    } else {
        // a number without a type: MLIR's parseAttribute gives it its default (f64, i64)
        let v = match p.attr()? {
            Attribute::Float { lit, ty: None } => Attribute::Float { lit, ty: Some(Type::Float(crate::FloatKind::F64)) },
            Attribute::Int { lit, ty: None } => Attribute::Int { lit, ty: Some(Type::int(64)) },
            v => v,
        };
        p.expect(")")?;
        Some(v)
    };
    if p.eat_kw("comdat") {
        p.expect("(")?;
        let c = p.attr()?;
        p.expect(")")?;
        props.push(named("comdat", c));
    }
    let dict = p.opt_dict()?;
    let mut region = p.empty_region();
    let ty = if p.eat(":") {
        let t = p.ty()?;
        if p.at(b'{') {
            region = p.region()?;
        }
        t
    } else if let Some(Attribute::Str { lit, .. }) = &value {
        LlvmType::Array(str_len(lit), Box::new(Type::int(8))).into()
    } else {
        return p.err("type can only be omitted for string globals");
    };
    props.push(named("sym_name", Attribute::Str { lit: Str::Owned(sym), ty: None }));
    props.push(named("global_type", Attribute::Type(ty)));
    if let Some(v) = value {
        props.push(named("value", v));
    }
    let (properties, attributes) = split(p, "llvm.mlir.global", props, dict);
    let loc = p.opt_loc()?;
    Ok(Operation { name: "llvm.mlir.global".into(), properties, attributes, regions: vec![region], loc, ..Operation::default() })
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn print_global<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
    let sym = str_of(prop(op, "sym_name")?)?;
    let Attribute::Type(ty) = prop(op, "global_type")? else { return None };
    let value = prop(op, "value");
    let [region] = op.regions.as_slice() else { return None };
    if !op.operands.is_empty() || !op.ty.results.is_empty() {
        return None;
    }
    let attrs = visible(op, &["sym_name", "global_type", "constant", "value", "linkage", "unnamed_addr", "thread_local_", "visibility_", "comdat"]);
    let string = matches!(value, Some(Attribute::Str { .. }));
    if string && !p.region_empty(*region) {
        return None;
    }
    if let Err(e) = print_common(op, p)? {
        return Some(Err(e));
    }
    Some((|| {
        if unit(op, "constant") {
            p.write_str("constant ")?;
        }
        p.sym_name(sym)?;
        p.write_char('(')?;
        if let Some(v) = value {
            write!(p, "{v}")?;
        }
        p.write_char(')')?;
        if let Some(c) = prop(op, "comdat") {
            write!(p, " comdat({c})")?;
        }
        p.attr_dict("", &attrs, &[])?;
        if !string {
            write!(p, " : {ty}")?;
            if !p.region_empty(*region) {
                p.write_char(' ')?;
                p.region(*region, false)?;
            }
        }
        p.loc(&op.loc)
    })())
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// `%r = llvm.shufflevector %a, %b [0, 1] attr-dict : vector<4xf32>`
pub(super) fn parse_shuffle<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
    let a = p.value()?;
    p.expect(",")?;
    let b = p.value()?;
    p.expect("[")?;
    let mask: Vec<i64> = p.list("]", |p| p.number())?;
    let dict = p.opt_dict()?;
    p.expect(":")?;
    let t = p.ty()?;
    let n = mask.len() as i64;
    let result = match &t {
        Type::Shaped(s) if s.kind == ShapedKind::Vector => {
            let scalable = s.shape.as_ref().is_some_and(|d| d.iter().any(|d| matches!(d, Dim::Scalable(_))));
            let mut r = (**s).clone();
            r.shape = Some(vec![if scalable { Dim::Scalable(n) } else { Dim::Static(n) }]);
            Type::Shaped(Box::new(r))
        }
        Type::Extended(e) if e.name == "llvm.vec" && let Some(r) = llvm_vec_of(e.body.as_deref().unwrap_or(""), n) => r,
        _ => return p.err("expected an LLVM compatible vector type"),
    };
    let (properties, attributes) = split(p, "llvm.shufflevector", vec![named("mask", Attribute::dense_i32(&mask))], dict);
    let loc = p.opt_loc()?;
    Ok(Operation { name: "llvm.shufflevector".into(), operands: vec![a, b], properties, attributes, ty: FunctionType { inputs: vec![t.clone(), t], results: vec![result] }, loc, ..Operation::default() })
}

/// `!llvm.vec<n x T>` (`!llvm.vec<? x n x T>` scalable) of the elements of `!llvm.vec<body>`
pub(super) fn llvm_vec_of(body: &str, n: i64) -> Option<Type<'static>> {
    let body = body.trim();
    let body = body.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(body);
    let (scalable, rest) = match body.strip_prefix('?') {
        Some(r) => (true, r.trim_start().strip_prefix('x')?.trim_start()),
        None => (false, body),
    };
    let (_, elem) = rest.split_once('x')?;
    let text = alloc::format!("!llvm.vec<{}{n} x {}>", if scalable { "? x " } else { "" }, elem.trim());
    crate::parse::Parser::<'_, '_, crate::parse::NoOps>::read(&text, |q| q.ty()).ok().map(|t| t.owned())
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn print_shuffle<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
    let ([a, b], [ta, tb], [_]) = (op.operands.as_slice(), op.ty.inputs.as_slice(), op.ty.results.as_slice()) else { return None };
    if ta != tb {
        return None;
    }
    let mask = prop(op, "mask")?.dense_values()?;
    let attrs = visible(op, &["mask"]);
    Some((|| {
        p.op_name(&op.name)?;
        p.write_char(' ')?;
        p.value(*a)?;
        p.write_str(", ")?;
        p.value(*b)?;
        p.write_str(" [")?;
        for (i, m) in mask.iter().enumerate() {
            write!(p, "{}{m}", if i > 0 { ", " } else { "" })?;
        }
        p.write_char(']')?;
        p.attr_dict("", &attrs, &[])?;
        // (`custom<ShuffleType>` after it prints nothing, its space before it stays)
        write!(p, " : {ta} ")?;
        p.loc(&op.loc)
    })())
}

/// The name of a debug intrinsic and of its value
pub(super) const DBG: [(&str, &str); 2] = [("llvm.intr.dbg.value", "value"), ("llvm.intr.dbg.declare", "addr")];

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// `llvm.intr.dbg.value #var #expr? = %v : t attr-dict`
pub(super) fn parse_dbg<'a, const K: usize, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
    let name = DBG[K].0;
    let var = p.attr()?;
    let expr = if p.at(b'=') { Attribute::dialect_with("llvm.di_expression", "") } else { p.attr()? };
    let expr = match expr {
        Attribute::Extended { ext, .. } if ext.name == "llvm.di_expression" && ext.body.as_deref().is_none_or(str::is_empty) => crate::parse::Parser::<'_, '_, crate::parse::NoOps>::read("#llvm.di_expression<>", |q| q.attr()).map(|a| a.owned())?,
        e => e,
    };
    p.expect("=")?;
    let v = p.value()?;
    p.expect(":")?;
    let t = p.ty()?;
    let dict = p.opt_dict()?;
    let (properties, attributes) = split(p, name, vec![named("varInfo", var), named("locationExpr", expr)], dict);
    let loc = p.opt_loc()?;
    Ok(Operation { name: name.into(), operands: vec![v], properties, attributes, ty: FunctionType { inputs: vec![t], results: Vec::new() }, loc, ..Operation::default() })
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn print_dbg<'a, O: crate::Registry<'a>, const K: usize>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
    let ([v], [t]) = (op.operands.as_slice(), op.ty.inputs.as_slice()) else { return None };
    let var = prop(op, "varInfo")?;
    let expr = prop(op, "locationExpr").filter(|e| e.to_string() != "#llvm.di_expression<>");
    let attrs = visible(op, &["varInfo", "locationExpr"]);
    Some((|| {
        p.op_name(&op.name)?;
        write!(p, " {var}")?;
        if let Some(e) = expr {
            write!(p, " {e}")?;
        }
        p.write_str(" = ")?;
        p.value(*v)?;
        write!(p, " : {t}")?;
        p.attr_dict("", &attrs, &[])?;
        p.loc(&op.loc)
    })())
}

pub(super) const ICMP: [&str; 10] = ["eq", "ne", "slt", "sle", "sgt", "sge", "ult", "ule", "ugt", "uge"];

pub(super) const FCMP: [&str; 16] = ["_false", "oeq", "ogt", "oge", "olt", "ole", "one", "ord", "ueq", "ugt", "uge", "ult", "ule", "une", "uno", "_true"];

pub(super) const TAIL_KINDS: [&str; 4] = ["none", "tail", "musttail", "notail"];

pub(super) const DYNAMIC_INDEX: i64 = i32::MIN as i64;

pub(super) const GEP_INBOUNDS_FLAG: i64 = 1;

pub(super) const GEP_NUSW: i64 = 2;

pub(super) const GEP_NUW: i64 = 4;

#[cfg(any())] // phase 4 2c: gated
impl PeekWs for Parser<'_, '_, O> {
    fn peek_ws(&mut self) -> Option<u8> {
        self.here();
        self.peek()
    }
}

impl<'a> From<LlvmType<'a>> for Type<'a> {
    #[inline]
    fn from(l: LlvmType<'a>) -> Self {
        let (m, body) = l.parts(&mut Vec::new());
        Type::Extended(alloc::boxed::Box::new(Extended { name: Str::Owned(format!("llvm.{m}")), body: body.map(Str::Owned), params: Vec::new() }))
    }
}
