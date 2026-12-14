//! llvm 方言几个 op 共用的读写片段（自旧 mliruno `_syntax.rs` 搬入）。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, BlockId, Extended, IntoStatic, NamedAttr, Str, Type, ValueId};

use super::{UnnamedAddr, Visibility};
use crate::{Cases, Cursor, ParseError, Printer, SsaCfg};

/// `#llvm.linkage<..>` 的取值
const LINKAGES: [&str; 11] = ["private", "internal", "available_externally", "linkonce", "weak", "common", "appending", "extern_weak", "linkonce_odr", "weak_odr", "external"];

/// `llvm.mlir.global` / `llvm.mlir.alias` 符号前面的部分（MLIR 的 `parseCommonGlobalAndAlias`）
pub(super) struct Common {
    pub(super) linkage: Attribute<'static>,
    pub(super) visibility: Visibility,
    pub(super) thread_local: bool,
    pub(super) unnamed_addr: UnnamedAddr,
    /// 只有允许时（`constant` 参数）才读
    pub(super) constant: bool,
}

/// 方言属性 `#<dialect><<word>>`，如 `#llvm.linkage<external>`
pub(super) fn dialect_attr(dialect: &str, word: &str) -> Attribute<'static> {
    Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Owned(String::from(dialect)), body: Some(Str::Owned(alloc::format!("<{word}>"))), params: Vec::new() }), ty: None }
}

/// `#<dialect><word>` 里的 `word`；不是这个方言属性时为 `None`
pub(super) fn dialect_word<'s>(a: &'s Attribute<'_>, dialect: &str) -> Option<&'s str> {
    match a {
        Attribute::Extended { ext, .. } if &*ext.name == dialect => ext.body.as_deref()?.strip_prefix('<')?.strip_suffix('>').map(str::trim),
        _ => None,
    }
}

/// 读 `linkage? visibility? thread_local? unnamed_addr? constant?`（顺序同 MLIR：链接属性只能在最前）
pub(super) fn parse_common(p: &mut Cursor<'_, '_>, constant: bool) -> Result<Common, ParseError> {
    let mut c = Common { linkage: dialect_attr("llvm.linkage", "external"), visibility: Visibility::Default, thread_local: false, unnamed_addr: UnnamedAddr::None, constant: false };
    let mut first = true;
    loop {
        p.ws();
        if p.peek() == Some(b'@') {
            break;
        }
        let start = p.pos();
        let Ok(word) = p.ident() else {
            p.seek(start);
            break;
        };
        if first && LINKAGES.contains(&word) {
            c.linkage = dialect_attr("llvm.linkage", word);
        } else if let Some(v) = Visibility::from_word(word).filter(|&v| v != Visibility::Default) {
            c.visibility = v;
        } else if word == "thread_local" {
            c.thread_local = true;
        } else if let Some(u) = UnnamedAddr::from_word(word).filter(|&u| u != UnnamedAddr::None) {
            c.unnamed_addr = u;
        } else if word == "constant" && constant {
            c.constant = true;
        } else {
            p.seek(start);
            return p.err(alloc::format!("unexpected `{word}`"));
        }
        first = false;
    }
    Ok(c)
}

/// 写 [`parse_common`] 读的部分（不含 `constant`），每项后带一个空格；链接属性不是 `#llvm.linkage<..>` 时为 `None`
pub(super) fn print_common(linkage: &Attribute<'_>, visibility: Visibility, thread_local: bool, unnamed_addr: UnnamedAddr) -> Option<String> {
    let mut out = String::from(dialect_word(linkage, "llvm.linkage")?);
    out.push(' ');
    for (on, word) in [(visibility != Visibility::Default, visibility.word()), (thread_local, "thread_local"), (unnamed_addr != UnnamedAddr::None, unnamed_addr.word())] {
        if on {
            out.push_str(word);
            out.push(' ');
        }
    }
    Some(out)
}

/// 整数属性 `v : i<width>`
pub(super) fn int_attr(v: i64, width: u32) -> Attribute<'static> {
    Attribute::Int { lit: Str::Owned(alloc::format!("{v}")), ty: Some(Type::int(width)) }
}

/// 字符串字面量 `lit`（转义未展开）的字节数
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

/// 从属性列表里取出名为 `name` 的一项（其余留在原处）
pub(super) fn take(attrs: &mut Vec<NamedAttr<'static>>, name: &str) -> Option<Attribute<'static>> {
    let i = attrs.iter().position(|a| &*a.name == name)?;
    attrs.remove(i).value
}

/// 把 `(名字, 值)` 并进属性列表并按名字排序（打印 attr-dict 前把放在 property 里的项放回去）
pub(super) fn with_props(attrs: &[NamedAttr<'static>], props: &[(&'static str, Option<Attribute<'static>>)]) -> Vec<NamedAttr<'static>> {
    let mut all = attrs.to_vec();
    for (n, v) in props {
        if let Some(v) = v {
            all.push(mlircontext::NamedAttr::of(n, v.clone()));
        }
    }
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
}

/// 比较 op 的 `"pred" %lhs, %rhs attr-dict : type`：返回谓词词、两个操作数、属性、结果类型（同形状的 i1）
pub(super) fn parse_cmp<'a>(ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<(&'a str, ValueId, ValueId, Vec<NamedAttr<'static>>, Type<'static>), ParseError> {
    p.ws();
    let pred = p.string()?;
    let lhs = p.value(ssa)?;
    p.expect(",")?;
    let rhs = p.value(ssa)?;
    let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
    p.expect(":")?;
    let ty = p.ty()?.into_static();
    p.typed(ssa, lhs, ty.clone());
    p.typed(ssa, rhs, ty.clone());
    Ok((pred, lhs, rhs, attrs, ty.i1_like()))
}

/// 比较 op 的 ` "pred" %lhs, %rhs attr-dict : type`（`attrs` 已含要写出的 property）
pub(super) fn print_cmp(ssa: &SsaCfg<'_>, p: &Printer<'_>, pred: &str, lhs: ValueId, rhs: ValueId, attrs: &[NamedAttr<'_>]) -> String {
    alloc::format!(" \"{pred}\" {}, {}{} : {}", p.value(lhs), p.value(rhs), p.attr_dict(attrs, &[]), ssa.value(lhs).ty())
}

/// `[i, j, ..]`（`llvm.extractvalue` / `llvm.insertvalue` 的位置、`llvm.shufflevector` 的 mask）
pub(super) fn parse_position(p: &mut Cursor<'_, '_>) -> Result<Vec<i64>, ParseError> {
    p.expect("[")?;
    p.list("]", |p| {
        let neg = p.eat("-");
        let n: i64 = p.number()?;
        Ok(if neg { -n } else { n })
    })
}

/// 位置属性 `array<iN: ..>`
pub(super) fn position_attr(pos: &[i64], width: u32) -> Attribute<'static> {
    Attribute::DenseArray { ty: Type::int(width), values: pos.iter().map(|i| Str::Owned(alloc::format!("{i}"))).collect() }
}

/// 位置属性里的下标
pub(super) fn position_of(a: &Attribute<'_>) -> Vec<i64> {
    match a {
        Attribute::DenseArray { values, .. } => values.iter().filter_map(|v| v.parse().ok()).collect(),
        _ => Vec::new(),
    }
}

/// 打印位置 `[i, j, ..]`
pub(super) fn print_position(a: &Attribute<'_>) -> String {
    let pos: Vec<String> = position_of(a).iter().map(|i| alloc::format!("{i}")).collect();
    alloc::format!("[{}]", pos.join(", "))
}

/// 聚合类型 `ty` 按 `pos` 一层层取下去的元素类型（MLIR 的 `getInsertExtractValueElementType`）；
/// `ty` 不是 `!llvm.struct` / `!llvm.array` 或下标越界时为 `None`
pub(super) fn element_type(ty: &Type<'_>, pos: &[i64]) -> Option<Type<'static>> {
    let mut t = ty.clone().into_static();
    for &i in pos {
        let Type::Extended(e) = &t else { return None };
        let body = e.body.as_deref()?.trim().strip_prefix('<')?.strip_suffix('>')?.trim();
        let elem = match &*e.name {
            "llvm.array" => {
                let (n, elem) = body.split_once('x')?;
                if i < 0 || i >= n.trim().parse::<i64>().ok()? {
                    return None;
                }
                elem.trim()
            }
            "llvm.struct" => {
                // 跳过名字 `"name",`，再跳过 `packed`
                let rest = if body.starts_with('"') { body[1 + body[1..].find('"')? + 1..].trim_start().strip_prefix(',')?.trim_start() } else { body };
                let rest = rest.strip_prefix("packed").unwrap_or(rest).trim_start();
                let fields = rest.strip_prefix('(')?.strip_suffix(')')?;
                *split_top(fields).get(usize::try_from(i).ok()?)?
            }
            _ => return None,
        };
        t = llvm_nested_type(elem)?;
    }
    Some(t)
}

/// llvm 类型体里的元素类型原文：llvm 方言类型在里面省略 `!llvm.` 前缀（`array<2 x f32>`、`ptr`）
pub(super) fn llvm_nested_type(s: &str) -> Option<Type<'static>> {
    const LLVM_TYPES: [&str; 11] = ["array", "struct", "ptr", "vec", "func", "void", "label", "metadata", "token", "x86_amx", "target"];
    let head = s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').next().unwrap_or("");
    if LLVM_TYPES.contains(&head) {
        return crate::text::parse_type(&alloc::format!("!llvm.{s}")).ok();
    }
    crate::text::parse_type(s).ok()
}

/// 按最外层逗号切开（括号、尖括号、方括号、花括号、字符串里的逗号不算）
pub(super) fn split_top(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut start, mut in_str) = (0i32, 0, false);
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\\' if in_str => i += 1,
            b'"' => in_str = !in_str,
            b'(' | b'<' | b'[' | b'{' if !in_str => depth += 1,
            b')' | b'>' | b']' | b'}' if !in_str => depth -= 1,
            b',' if !in_str && depth == 0 => {
                out.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    if !s[start..].trim().is_empty() {
        out.push(s[start..].trim());
    }
    out
}

/// 尾调用种类的关键字（`#llvm.tailcallkind<..>`）
const TAIL_CALL_KINDS: [&str; 4] = ["none", "tail", "musttail", "notail"];

/// 调用前的 `cconv? tailcallkind?`（`tail` 为假时只读调用约定，如 `llvm.invoke`）：返回 `#llvm.cconv<..>`、`#llvm.tailcallkind<..>`
pub(super) fn parse_call_keywords(p: &mut Cursor<'_, '_>, tail: bool) -> Result<(Option<Attribute<'static>>, Option<Attribute<'static>>), ParseError> {
    let (mut cconv, mut kind) = (None, None);
    p.ws();
    if p.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
        let w = p.ident()?;
        if tail && TAIL_CALL_KINDS.contains(&w) {
            kind = Some(dialect_attr("llvm.tailcallkind", w));
        } else {
            cconv = Some(dialect_attr("llvm.cconv", w));
            p.ws();
            if tail && p.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
                let w = p.ident()?;
                if !TAIL_CALL_KINDS.contains(&w) {
                    return p.err(alloc::format!("unknown tail call kind '{w}'"));
                }
                kind = Some(dialect_attr("llvm.tailcallkind", w));
            }
        }
    }
    Ok((cconv, kind))
}

/// 调用前的 `cconv tailcallkind `（取缺省值的不写）
pub(super) fn print_call_keywords(cconv: &Option<Attribute<'static>>, kind: Option<&Option<Attribute<'static>>>) -> String {
    let mut out = String::new();
    if let Some(w) = cconv.as_ref().and_then(|a| dialect_word(a, "llvm.cconv")).filter(|w| *w != "ccc") {
        out.push_str(w);
        out.push(' ');
    }
    if let Some(w) = kind.and_then(Option::as_ref).and_then(|a| dialect_word(a, "llvm.tailcallkind")).filter(|w| *w != "none") {
        out.push_str(w);
        out.push(' ');
    }
    out
}

/// 被调用者：间接调用的函数指针 `%f`，或直接调用的符号 `@f`
pub(super) fn parse_callee<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>) -> Result<(Option<ValueId>, Option<Attribute<'static>>), ParseError> {
    p.ws();
    if p.peek() == Some(b'%') {
        return Ok((Some(p.value(ssa)?), None));
    }
    match p.attr()?.into_static() {
        a @ Attribute::SymbolRef(_) => Ok((None, Some(a))),
        _ => p.err("expected a symbol reference or a function pointer"),
    }
}

/// 可选的 `vararg(type)`
pub(super) fn parse_vararg(p: &mut Cursor<'_, '_>) -> Result<Option<Attribute<'static>>, ParseError> {
    if !p.eat_kw("vararg") {
        return Ok(None);
    }
    p.expect("(")?;
    let t = p.ty()?.into_static();
    p.expect(")")?;
    // 类型体按 MLIR 的写法规范化（`!llvm.struct<..>` 在里面写成 `struct<..>`）
    let t = llvm_func_parts(&t).map_or(t, |(ins, res, va)| llvm_func_type(&ins, res.as_ref(), va));
    Ok(Some(Attribute::Type(t)))
}

/// ` vararg(type)`（没有为空串）
pub(super) fn print_vararg(v: &Option<Attribute<'static>>) -> String {
    match v {
        Some(Attribute::Type(t)) => alloc::format!(" vararg({t})"),
        Some(a) => alloc::format!(" vararg({a})"),
        None => String::new(),
    }
}

/// 读到的 operand bundle：平铺的操作数、各 bundle 的操作数个数（`array<i32: ..>`）、标签（`["tag", ..]`，没有 bundle 时没有）
pub(super) struct Bundles {
    pub(super) operands: Vec<ValueId>,
    pub(super) sizes: Attribute<'static>,
    pub(super) tags: Option<Attribute<'static>>,
}

/// 可选的 `["tag"(%a, %b : t, u), "tag2"()]`
pub(super) fn parse_bundles<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>) -> Result<Bundles, ParseError> {
    let (mut operands, mut sizes, mut tags) = (Vec::new(), Vec::new(), Vec::new());
    if p.eat("[") && !p.eat("]") {
        loop {
            p.ws();
            let tag = p.string()?;
            p.expect("(")?;
            let mut n = 0;
            if !p.eat(")") {
                let vs = p.values(ssa)?;
                p.expect(":")?;
                let ts = p.types()?;
                p.expect(")")?;
                if vs.len() != ts.len() {
                    return p.err(alloc::format!("expected {} types for operand bundle operands for operand bundle #{}, but actually got {}", vs.len(), tags.len(), ts.len()));
                }
                for (v, t) in vs.iter().zip(ts) {
                    p.typed(ssa, *v, t.into_static());
                }
                n = vs.len();
                operands.extend(vs);
            }
            sizes.push(n as i64);
            tags.push(Attribute::Str { lit: Str::Owned(String::from(tag)), ty: None });
            if !p.eat(",") {
                break;
            }
        }
        p.expect("]")?;
    }
    let tags = (!tags.is_empty()).then_some(Attribute::Array(tags));
    Ok(Bundles { operands, sizes: position_attr(&sizes, 32), tags })
}

/// ` ["tag"(%a : t), ..]`（没有 bundle 为空串）
pub(super) fn print_bundles(p: &Printer<'_>, ssa: &SsaCfg<'_>, operands: &[ValueId], sizes: &Attribute<'_>, tags: &Option<Attribute<'static>>) -> String {
    let sizes = position_of(sizes);
    if sizes.is_empty() {
        return String::new();
    }
    let tags: &[Attribute<'static>] = match tags {
        Some(Attribute::Array(t)) => t,
        _ => &[],
    };
    let mut at = 0;
    let parts: Vec<String> = sizes
        .iter()
        .enumerate()
        .map(|(i, &n)| {
            let vs = &operands[at..at + n as usize];
            at += n as usize;
            let tag = match tags.get(i) {
                Some(Attribute::Str { lit, .. }) => alloc::format!("\"{lit}\""),
                Some(a) => alloc::format!("{a}"),
                None => String::from("\"\""),
            };
            if vs.is_empty() {
                return alloc::format!("{tag}()");
            }
            let ts: Vec<Type<'_>> = vs.iter().map(|v| ssa.value(*v).ty().clone()).collect();
            alloc::format!("{tag}({} : {})", p.values(vs), Type::join(&ts))
        })
        .collect();
    alloc::format!(" [{}]", parts.join(", "))
}

/// 调用的签名 `: (fnptr-type ,)? (args {attrs}) -> results`：给参数（`fnptr` 与 `args`）定类型，
/// 返回结果类型、参数属性、结果属性
pub(super) fn parse_call_sig<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>, fnptr: Option<ValueId>, args: &[ValueId]) -> Result<(Vec<Type<'static>>, Option<Attribute<'static>>, Option<Attribute<'static>>), ParseError> {
    p.expect(":")?;
    if let Some(f) = fnptr {
        let t = p.ty()?.into_static();
        p.typed(ssa, f, t);
        p.expect(",")?;
    }
    let a = crate::function::parse_args(p)?;
    let (results, res_attrs) = crate::function::parse_results(p)?;
    if a.types.len() != args.len() {
        return p.err(alloc::format!("{} operands present, but expected {}", args.len(), a.types.len()));
    }
    if results.len() > 1 {
        return p.err("expected function with 0 or 1 result");
    }
    for (v, t) in args.iter().zip(&a.types) {
        p.typed(ssa, *v, t.clone());
    }
    Ok((results, crate::function::per_value(a.attrs), crate::function::per_value(res_attrs)))
}

/// ` : (fnptr-type, )?(args {attrs}) -> results`（没有结果写 `-> ()`）
pub(super) fn print_call_sig(ssa: &SsaCfg<'_>, fnptr: Option<ValueId>, args: &[ValueId], results: &[Type<'_>], arg_attrs: &Option<Attribute<'static>>, res_attrs: &Option<Attribute<'static>>) -> String {
    let mut out = String::from(" : ");
    if let Some(f) = fnptr {
        out.push_str(&alloc::format!("{}, ", ssa.value(f).ty()));
    }
    let ins: Vec<String> = args.iter().enumerate().map(|(i, v)| alloc::format!("{}{}", ssa.value(*v).ty(), crate::function::dict_text(crate::function::dict_at(arg_attrs, i)))).collect();
    out.push_str(&alloc::format!("({})", ins.join(", ")));
    let rs = crate::function::print_results(results, res_attrs);
    out.push_str(if rs.is_empty() { " -> ()" } else { &rs });
    out
}

/// 后继块 `^bb` 或 `^bb(%a, %b : t, u)`
pub(super) fn parse_successor<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>) -> Result<(BlockId, Vec<ValueId>), ParseError> {
    let b = p.successor(ssa)?;
    if !p.eat("(") {
        return Ok((b, Vec::new()));
    }
    let vs = p.values(ssa)?;
    p.expect(":")?;
    let ts = p.types()?;
    p.expect(")")?;
    if vs.len() != ts.len() {
        return p.err("as many types as operands");
    }
    for (v, t) in vs.iter().zip(ts) {
        p.typed(ssa, *v, t.into_static());
    }
    Ok((b, vs))
}

/// 后继块 `^bb` / `^bb(%a : t)`
pub(super) fn print_successor(p: &Printer<'_>, ssa: &SsaCfg<'_>, b: BlockId, vs: &[ValueId]) -> String {
    if vs.is_empty() {
        return p.label(b);
    }
    let ts: Vec<Type<'_>> = vs.iter().map(|v| ssa.value(*v).ty().clone()).collect();
    alloc::format!("{}({} : {})", p.label(b), p.values(vs), Type::join(&ts))
}

/// `!llvm.func<ret (args, ...)>`：结果为空时 `void`；元素类型按 llvm 类型体的写法去掉 `!llvm.` 前缀
pub(super) fn llvm_func_type(inputs: &[Type<'_>], result: Option<&Type<'_>>, variadic: bool) -> Type<'static> {
    let short = |t: &Type<'_>| {
        let s = alloc::format!("{t}");
        String::from(s.strip_prefix("!llvm.").unwrap_or(&s))
    };
    let mut args: Vec<String> = inputs.iter().map(short).collect();
    if variadic {
        args.push(String::from("..."));
    }
    let ret = result.map_or_else(|| String::from("void"), short);
    let body = alloc::format!("<{ret} ({})>", args.join(", "));
    Type::Extended(alloc::boxed::Box::new(Extended { name: Str::Owned(String::from("llvm.func")), body: Some(Str::Owned(body)), params: Vec::new() }))
}

/// [`llvm_func_type`] 的反面：参数类型、结果类型（`void` 为 `None`）、是否变参；不是 `!llvm.func` 时为 `None`
pub(super) fn llvm_func_parts(ty: &Type<'_>) -> Option<(Vec<Type<'static>>, Option<Type<'static>>, bool)> {
    let Type::Extended(e) = ty else { return None };
    if &*e.name != "llvm.func" {
        return None;
    }
    let body = e.body.as_deref()?.trim().strip_prefix('<')?.strip_suffix('>')?.trim();
    // 结果类型与参数表之间：最外层的 ` (`
    let (mut depth, mut split) = (0i32, None);
    for (i, c) in body.char_indices() {
        match c {
            '<' | '[' | '{' => depth += 1,
            '>' | ']' | '}' => depth -= 1,
            '(' if depth == 0 && split.is_none() && body[..i].ends_with(' ') => split = Some(i),
            _ => {}
        }
    }
    let i = split?;
    let ret = body[..i].trim();
    let params = body[i..].strip_prefix('(')?.strip_suffix(')')?;
    let mut variadic = false;
    let mut inputs = Vec::new();
    for a in split_top(params) {
        if a == "..." {
            variadic = true;
        } else {
            inputs.push(llvm_nested_type(a)?);
        }
    }
    let result = if ret == "void" { None } else { Some(llvm_nested_type(ret)?) };
    Some((inputs, result, variadic))
}

/// `llvm.func` 符号前的 `linkage? visibility? unnamed_addr? cconv?`
pub(super) struct FuncKeywords {
    pub(super) linkage: Attribute<'static>,
    pub(super) visibility: Visibility,
    pub(super) unnamed_addr: UnnamedAddr,
    pub(super) cconv: Attribute<'static>,
}

/// 读 [`FuncKeywords`]（MLIR `LLVMFuncOp::parse` 的顺序：链接、可见性、unnamed_addr、调用约定，各自可省）
pub(super) fn parse_func_keywords(p: &mut Cursor<'_, '_>) -> Result<FuncKeywords, ParseError> {
    let mut k = FuncKeywords { linkage: dialect_attr("llvm.linkage", "external"), visibility: Visibility::Default, unnamed_addr: UnnamedAddr::None, cconv: dialect_attr("llvm.cconv", "ccc") };
    let mut stage = 0;
    loop {
        p.ws();
        if p.peek() == Some(b'@') {
            break;
        }
        let word = p.ident()?;
        if stage < 1 && LINKAGES.contains(&word) {
            k.linkage = dialect_attr("llvm.linkage", word);
            stage = 1;
        } else if stage < 2 && let Some(v) = Visibility::from_word(word) {
            k.visibility = v;
            stage = 2;
        } else if stage < 3 && let Some(u) = UnnamedAddr::from_word(word) {
            k.unnamed_addr = u;
            stage = 3;
        } else if stage < 4 {
            k.cconv = dialect_attr("llvm.cconv", word);
            stage = 4;
        } else {
            return p.err(alloc::format!("unexpected `{word}`"));
        }
    }
    Ok(k)
}
