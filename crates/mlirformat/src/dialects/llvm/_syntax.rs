#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from llvm_more_ops.rs ----

pub(super) const LINKAGES: [&str; 11] = ["private", "internal", "available_externally", "linkonce", "weak", "common", "appending", "extern_weak", "linkonce_odr", "weak_odr", "external"];

pub(super) const VISIBILITIES: [&str; 3] = ["", "hidden", "protected"];

pub(super) const UNNAMED_ADDRS: [&str; 3] = ["", "local_unnamed_addr", "unnamed_addr"];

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

/// The name of a debug intrinsic and of its value
pub(super) const DBG: [(&str, &str); 2] = [("llvm.intr.dbg.value", "value"), ("llvm.intr.dbg.declare", "addr")];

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
