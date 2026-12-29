//! llvm 方言几个 op 共用的读写片段（自旧 mliruno `_syntax.rs` 搬入）。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Interners, StaticSingleAssignment, Sym, Ty, ValueId};

use super::{UnnamedAddr, Visibility};
use crate::{Body, Cases, Cursor, ParseError, Printer};

/// `#llvm.linkage<..>` 的取值
const LINKAGES: [&str; 11] = ["private", "internal", "available_externally", "linkonce", "weak", "common", "appending", "extern_weak", "linkonce_odr", "weak_odr", "external"];

/// `llvm.mlir.global` / `llvm.mlir.alias` 符号前面的部分（MLIR 的 `parseCommonGlobalAndAlias`）
pub(super) struct Common {
    pub(super) linkage: Attr,
    pub(super) visibility: Visibility,
    pub(super) thread_local: bool,
    pub(super) unnamed_addr: UnnamedAddr,
    /// 只有允许时（`constant` 参数）才读
    pub(super) constant: bool,
}

/// 方言属性 `#<dialect><<word>>`，如 `#llvm.linkage<external>`
pub(super) fn dialect_attr(itn: &Interners, dialect: &str, word: &str) -> Attr {
    Body::attr(itn, dialect, &alloc::format!("<{word}>"))
}

/// `#<dialect><word>` 里的 `word`；不是这个方言属性时为 `None`
pub(super) fn dialect_word<'s>(itn: &'s Interners, a: Attr, dialect: &str) -> Option<&'s str> {
    Body::of(itn, a, dialect)?.strip_prefix('<')?.strip_suffix('>').map(str::trim)
}

/// 字符串属性写成 `"..."`；不是字符串的照属性写
pub(super) fn str_text(itn: &Interners, a: Attr) -> String {
    Body::str(itn, a).map_or_else(|| Printer::attr_text(itn, a), Printer::quoted)
}

/// 读 `linkage? visibility? thread_local? unnamed_addr? constant?`（顺序同 MLIR：链接属性只能在最前）
pub(super) fn parse_common(p: &mut Cursor<'_, '_>, constant: bool) -> Result<Common, ParseError> {
    let mut c = Common { linkage: dialect_attr(p.interners(), "llvm.linkage", "external"), visibility: Visibility::Default, thread_local: false, unnamed_addr: UnnamedAddr::None, constant: false };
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
            c.linkage = dialect_attr(p.interners(), "llvm.linkage", word);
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
pub(super) fn print_common(itn: &Interners, linkage: Attr, visibility: Visibility, thread_local: bool, unnamed_addr: UnnamedAddr) -> Option<String> {
    let mut out = String::from(dialect_word(itn, linkage, "llvm.linkage")?);
    out.push(' ');
    for (on, word) in [(visibility != Visibility::Default, visibility.word()), (thread_local, "thread_local"), (unnamed_addr != UnnamedAddr::None, unnamed_addr.word())] {
        if on {
            out.push_str(word);
            out.push(' ');
        }
    }
    Some(out)
}

/// 字符串内容 `text` 的字节数：不合法 UTF-8 的字节 b 存成字符 `U+10FF00 + b`，算一个
pub(super) fn str_len(text: &str) -> usize {
    text.chars().map(|c| if is_raw_byte(c) { 1 } else { c.len_utf8() }).sum()
}

/// 字符串内容里代表一个不合法 UTF-8 字节的字符
pub(super) fn is_raw_byte(c: char) -> bool {
    ('\u{10FF00}'..='\u{10FFFF}').contains(&c)
}

/// 从属性列表里取出名为 `name` 的一项（其余留在原处）；没有值的写法取出后为 `None`
pub(super) fn take(itn: &Interners, attrs: &mut Vec<(Sym, Attr)>, name: &str) -> Option<Attr> {
    let i = attrs.iter().position(|&(n, _)| itn.sym_str(n) == name)?;
    Some(attrs.remove(i).1).filter(|&a| a != Attr::UNIT)
}

/// 把 `(名字, 值)` 并进属性列表并按名字排序（打印 attr-dict 前把放在 property 里的项放回去）
pub(super) fn with_props(itn: &Interners, attrs: &[(Sym, Attr)], props: &[(&str, Option<Attr>)]) -> Vec<(Sym, Attr)> {
    let mut all = attrs.to_vec();
    all.extend(props.iter().filter_map(|&(n, v)| Some((itn.sym(n), v?))));
    all.sort_by(|a, b| itn.sym_str(a.0).cmp(itn.sym_str(b.0)));
    all
}

/// 比较 op 的 `"pred" %lhs, %rhs attr-dict : type`：返回谓词词、两个操作数、属性、结果类型（同形状的 i1）
pub(super) fn parse_cmp(ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, '_>) -> Result<(String, ValueId, ValueId, Vec<(Sym, Attr)>, Ty), ParseError> {
    p.ws();
    let pred = p.string()?;
    let lhs = p.value(ssa)?;
    p.expect(",")?;
    let rhs = p.value(ssa)?;
    let attrs = p.opt_dict()?;
    p.expect(":")?;
    let ty = p.ty()?;
    p.typed(ssa, lhs, ty);
    p.typed(ssa, rhs, ty);
    Ok((pred, lhs, rhs, attrs, crate::Shaped::i1_like(ty, ssa.cfg().interners())))
}

/// 比较 op 的 ` "pred" %lhs, %rhs attr-dict : type`（`attrs` 已含要写出的 property）
pub(super) fn print_cmp(ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>, pred: &str, lhs: ValueId, rhs: ValueId, attrs: &[(Sym, Attr)]) -> String {
    let itn = ssa.cfg().interners();
    alloc::format!(" \"{pred}\" {}, {}{} : {}", p.value(lhs), p.value(rhs), p.attr_dict(itn, attrs, &[]), Printer::type_text(itn, ssa.value(lhs).ty()))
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
pub(super) fn position_attr(itn: &Interners, pos: &[i64], width: u32) -> Attr {
    itn.attr(AttrData::DenseArray { elem: itn.int(width), values: pos.into() })
}

/// 位置属性里的下标
pub(super) fn position_of(itn: &Interners, a: Attr) -> &[i64] {
    match itn.attr_data(a) {
        AttrData::DenseArray { values, .. } => values,
        _ => &[],
    }
}

/// 打印位置 `[i, j, ..]`
pub(super) fn print_position(itn: &Interners, a: Attr) -> String {
    let pos: Vec<String> = position_of(itn, a).iter().map(|i| alloc::format!("{i}")).collect();
    alloc::format!("[{}]", pos.join(", "))
}

/// 聚合类型 `ty` 按 `pos` 一层层取下去的元素类型（MLIR 的 `getInsertExtractValueElementType`）；
/// `ty` 不是 `!llvm.struct` / `!llvm.array` 或下标越界时为 `None`
pub(super) fn element_type(itn: &Interners, ty: Ty, pos: &[i64]) -> Option<Ty> {
    let mut t = ty;
    for &i in pos {
        let name = Body::name_ty(itn, t)?;
        let body = Body::of_ty(itn, t, name)?.trim().strip_prefix('<')?.strip_suffix('>')?.trim();
        let elem = match name {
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
        t = llvm_nested_type(itn, elem)?;
    }
    Some(t)
}

/// llvm 类型体里的元素类型原文：llvm 方言类型在里面省略 `!llvm.` 前缀（`array<2 x f32>`、`ptr`）
pub(super) fn llvm_nested_type(itn: &Interners, s: &str) -> Option<Ty> {
    const LLVM_TYPES: [&str; 11] = ["array", "struct", "ptr", "vec", "func", "void", "label", "metadata", "token", "x86_amx", "target"];
    let head = s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').next().unwrap_or("");
    if LLVM_TYPES.contains(&head) {
        // `array <500 x i32>` 这类类型名和 `<` 之间带空格的写法也收
        return crate::Cursor::parse_type(itn, &alloc::format!("!llvm.{head}{}", s[head.len()..].trim_start())).ok();
    }
    crate::Cursor::parse_type(itn, s).ok()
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
pub(super) fn parse_call_keywords(p: &mut Cursor<'_, '_>, tail: bool) -> Result<(Option<Attr>, Option<Attr>), ParseError> {
    let (mut cconv, mut kind) = (None, None);
    p.ws();
    if p.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
        let w = p.ident()?;
        if tail && TAIL_CALL_KINDS.contains(&w) {
            kind = Some(dialect_attr(p.interners(), "llvm.tailcallkind", w));
        } else {
            cconv = Some(dialect_attr(p.interners(), "llvm.cconv", w));
            p.ws();
            if tail && p.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
                let w = p.ident()?;
                if !TAIL_CALL_KINDS.contains(&w) {
                    return p.err(alloc::format!("unknown tail call kind '{w}'"));
                }
                kind = Some(dialect_attr(p.interners(), "llvm.tailcallkind", w));
            }
        }
    }
    Ok((cconv, kind))
}

/// 调用前的 `cconv tailcallkind `（取缺省值的不写）
pub(super) fn print_call_keywords(itn: &Interners, cconv: Option<Attr>, kind: Option<Attr>) -> String {
    let mut out = String::new();
    if let Some(w) = cconv.and_then(|a| dialect_word(itn, a, "llvm.cconv")).filter(|w| *w != "ccc") {
        out.push_str(w);
        out.push(' ');
    }
    if let Some(w) = kind.and_then(|a| dialect_word(itn, a, "llvm.tailcallkind")).filter(|w| *w != "none") {
        out.push_str(w);
        out.push(' ');
    }
    out
}

/// 被调用者：间接调用的函数指针 `%f`，或直接调用的符号 `@f`
pub(super) fn parse_callee<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>) -> Result<(Option<ValueId>, Option<Attr>), ParseError> {
    p.ws();
    if p.peek() == Some(b'%') {
        return Ok((Some(p.value(ssa)?), None));
    }
    let a = p.attr()?;
    match p.interners().attr_data(a) {
        AttrData::SymbolRef(_) => Ok((None, Some(a))),
        _ => p.err("expected a symbol reference or a function pointer"),
    }
}

/// 可选的 `vararg(type)`
pub(super) fn parse_vararg(itn: &Interners, p: &mut Cursor<'_, '_>) -> Result<Option<Attr>, ParseError> {
    if !p.eat_kw("vararg") {
        return Ok(None);
    }
    p.expect("(")?;
    let t = p.ty()?;
    p.expect(")")?;
    // 类型体按 MLIR 的写法规范化（`!llvm.struct<..>` 在里面写成 `struct<..>`）
    let t = llvm_func_parts(itn, t).map_or(t, |(ins, res, va)| llvm_func_type(itn, &ins, res, va));
    Ok(Some(itn.attr(AttrData::Type(t))))
}

/// ` vararg(type)`（没有为空串）
pub(super) fn print_vararg(itn: &Interners, v: Option<Attr>) -> String {
    v.map_or_else(String::new, |a| alloc::format!(" vararg({})", Printer::attr_text(itn, a)))
}

/// 读到的 operand bundle：平铺的操作数、各 bundle 的操作数个数（`array<i32: ..>`）、标签（`["tag", ..]`，没有 bundle 时没有）
pub(super) struct Bundles {
    pub(super) operands: Vec<ValueId>,
    pub(super) sizes: Attr,
    pub(super) tags: Option<Attr>,
}

/// 可选的 `["tag"(%a, %b : t, u), "tag2"()]`
pub(super) fn parse_bundles<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>) -> Result<Bundles, ParseError> {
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
                    p.typed(ssa, *v, t);
                }
                n = vs.len();
                operands.extend(vs);
            }
            sizes.push(n as i64);
            tags.push(Body::str_attr(p.interners(), &tag));
            if !p.eat(",") {
                break;
            }
        }
        p.expect("]")?;
    }
    let itn = p.interners();
    let tags = (!tags.is_empty()).then(|| itn.attr(AttrData::Array(tags.into())));
    Ok(Bundles { operands, sizes: position_attr(itn, &sizes, 32), tags })
}

/// ` ["tag"(%a : t), ..]`（没有 bundle 为空串）
pub(super) fn print_bundles(p: &Printer<'_>, ssa: &StaticSingleAssignment<'_>, operands: &[ValueId], sizes: Attr, tags: Option<Attr>) -> String {
    let itn = ssa.cfg().interners();
    let sizes = position_of(itn, sizes);
    if sizes.is_empty() {
        return String::new();
    }
    let tags = tags.and_then(|a| Body::array(itn, a)).unwrap_or(&[]);
    let mut at = 0;
    let parts: Vec<String> = sizes
        .iter()
        .enumerate()
        .map(|(i, &n)| {
            let vs = &operands[at..at + n as usize];
            at += n as usize;
            let tag = tags.get(i).map_or_else(|| String::from("\"\""), |&a| str_text(itn, a));
            if vs.is_empty() {
                return alloc::format!("{tag}()");
            }
            alloc::format!("{tag}({} : {})", p.values(vs), Printer::types_text(itn, vs.iter().map(|v| ssa.value(*v).ty())))
        })
        .collect();
    alloc::format!(" [{}]", parts.join(", "))
}

/// 调用的签名 `: (fnptr-type ,)? (args {attrs}) -> results`：给参数（`fnptr` 与 `args`）定类型，
/// 返回结果类型、参数属性、结果属性
pub(super) fn parse_call_sig<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>, fnptr: Option<ValueId>, args: &[ValueId]) -> Result<(Vec<Ty>, Option<Attr>, Option<Attr>), ParseError> {
    p.expect(":")?;
    if let Some(f) = fnptr {
        let t = p.ty()?;
        p.typed(ssa, f, t);
        p.expect(",")?;
    }
    let a = crate::ir::Args::parse(p)?;
    let (results, res_attrs) = crate::ir::Args::parse_results(p)?;
    if a.types.len() != args.len() {
        return p.err(alloc::format!("{} operands present, but expected {}", args.len(), a.types.len()));
    }
    if results.len() > 1 {
        return p.err("expected function with 0 or 1 result");
    }
    for (v, t) in args.iter().zip(&a.types) {
        p.typed(ssa, *v, *t);
    }
    let itn = p.interners();
    Ok((results, crate::ir::Args::per_value(itn, a.attrs), crate::ir::Args::per_value(itn, res_attrs)))
}

/// ` : (fnptr-type, )?(args {attrs}) -> results`（没有结果写 `-> ()`）
pub(super) fn print_call_sig(ssa: &StaticSingleAssignment<'_>, fnptr: Option<ValueId>, args: &[ValueId], results: &[Ty], arg_attrs: Option<Attr>, res_attrs: Option<Attr>) -> String {
    let itn = ssa.cfg().interners();
    let ty = |v: ValueId| Printer::type_text(itn, ssa.value(v).ty());
    let mut out = String::from(" : ");
    if let Some(f) = fnptr {
        out.push_str(&alloc::format!("{}, ", ty(f)));
    }
    let ins: Vec<String> = args.iter().enumerate().map(|(i, &v)| alloc::format!("{}{}", ty(v), crate::ir::Args::dict_text(itn, crate::ir::Args::dict_at(itn, &arg_attrs, i)))).collect();
    out.push_str(&alloc::format!("({})", ins.join(", ")));
    let rs = crate::ir::Args::print_results(itn, results, &res_attrs);
    out.push_str(if rs.is_empty() { " -> ()" } else { &rs });
    out
}

/// `!llvm.func<ret (args, ...)>`：结果为空时 `void`；元素类型按 llvm 类型体的写法去掉 `!llvm.` 前缀
pub(super) fn llvm_func_type(itn: &Interners, inputs: &[Ty], result: Option<Ty>, variadic: bool) -> Ty {
    let short = |t: Ty| {
        let s = Printer::type_text(itn, t);
        String::from(s.strip_prefix("!llvm.").unwrap_or(&s))
    };
    let mut args: Vec<String> = inputs.iter().copied().map(short).collect();
    if variadic {
        args.push(String::from("..."));
    }
    let ret = result.map_or_else(|| String::from("void"), short);
    let body = alloc::format!("<{ret} ({})>", args.join(", "));
    Body::ty(itn, "llvm.func", &body)
}

/// [`llvm_func_type`] 的反面：参数类型、结果类型（`void` 为 `None`）、是否变参；不是 `!llvm.func` 时为 `None`
pub(super) fn llvm_func_parts(itn: &Interners, ty: Ty) -> Option<(Vec<Ty>, Option<Ty>, bool)> {
    let body = Body::of_ty(itn, ty, "llvm.func")?.trim().strip_prefix('<')?.strip_suffix('>')?.trim();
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
            inputs.push(llvm_nested_type(itn, a)?);
        }
    }
    let result = if ret == "void" { None } else { Some(llvm_nested_type(itn, ret)?) };
    Some((inputs, result, variadic))
}

/// `llvm.func` 符号前的 `linkage? visibility? unnamed_addr? cconv?`
pub(super) struct FuncKeywords {
    pub(super) linkage: Attr,
    pub(super) visibility: Visibility,
    pub(super) unnamed_addr: UnnamedAddr,
    pub(super) cconv: Attr,
}

/// 读 [`FuncKeywords`]（MLIR `LLVMFuncOp::parse` 的顺序：链接、可见性、unnamed_addr、调用约定，各自可省）
pub(super) fn parse_func_keywords(p: &mut Cursor<'_, '_>) -> Result<FuncKeywords, ParseError> {
    let mut k = FuncKeywords { linkage: dialect_attr(p.interners(), "llvm.linkage", "external"), visibility: Visibility::Default, unnamed_addr: UnnamedAddr::None, cconv: dialect_attr(p.interners(), "llvm.cconv", "ccc") };
    let mut stage = 0;
    loop {
        p.ws();
        if p.peek() == Some(b'@') {
            break;
        }
        let word = p.ident()?;
        if stage < 1 && LINKAGES.contains(&word) {
            k.linkage = dialect_attr(p.interners(), "llvm.linkage", word);
            stage = 1;
        } else if stage < 2 && let Some(v) = Visibility::from_word(word) {
            k.visibility = v;
            stage = 2;
        } else if stage < 3 && let Some(u) = UnnamedAddr::from_word(word) {
            k.unnamed_addr = u;
            stage = 3;
        } else if stage < 4 {
            k.cconv = dialect_attr(p.interners(), "llvm.cconv", word);
            stage = 4;
        } else {
            return p.err(alloc::format!("unexpected `{word}`"));
        }
    }
    Ok(k)
}
