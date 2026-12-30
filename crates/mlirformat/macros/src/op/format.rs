//! `format = ".."` 段：IR 文字格式（MLIR 声明式 assembly format 语法）在编译期解析成元素序列，
//! 再生成该 op 的 `IRParse` / `IRPrint` 代码。
//!
//! 语法借鉴旧 mliruno mlirformat 的 `Elem::list`：字面量 `` `kw` ``、变量 `$x`、`type($x)`、`qualified(..)`、
//! `functional-type(..)`、`attr-dict`、`attr-dict-with-keyword`、`prop-dict`、可选组 `(..)?`（锚点 `^`）、
//! 二选一 `(..):(..)?`、`custom<Name>(..)`、`ref(..)`、`oilist(..)`。

/// 一个格式元素
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Elem {
    /// `` `kw` ``、`` `,` ``；`` `` `` 为空（只控制空格），`` `\n` `` 换行
    Lit(String),
    /// `$x`
    Var(String),
    /// `qualified($x)`
    QVar(String),
    /// `type($x)`；`qualified(type($x))` 时第二项为真
    TypeOf(String, bool),
    /// `type($a, $b)`：几个分组的类型合成一个列表
    TypeList(Vec<String>),
    /// `functional-type($a, $b)`；一边写 `operands` / `results` 时为全部 operand / 结果（读入时展开成字段名）
    FnType(Vec<String>, Vec<String>),
    /// `operands`：全部 operand 平铺、逗号分隔（读入时展开成各 operand 字段名，见 `whole`）
    Operands(Vec<String>),
    /// `regions`：全部 region，逗号分隔（读入时展开成各 region 字段名，见 `whole`）
    Regions(Vec<String>),
    /// `attr-dict`（假）/ `attr-dict-with-keyword`（真）
    AttrDict(bool),
    /// `prop-dict`
    PropDict,
    /// `( .. )?`：锚点变量出现时整组出现
    Group { anchor: String, elems: Vec<Elem> },
    /// `( then ):( other )?`
    Either { anchor: String, then: Vec<Elem>, other: Vec<Elem> },
    /// `custom<Name>(args)`：由手写的读写函数处理
    Custom { name: String, args: Vec<Elem> },
    /// `oilist(a | b | ..)`：几个子句，次序任意、各至多一次
    OiList(Vec<Elem>),
    /// `index_list($dynamic, $static)`：动态值与静态整数混排的列表 `[%a, 4, %b]`（MLIR 的 `DynamicIndexList`），
    /// 静态数组里的 `i64::MIN` 处依次取动态值；所有方言共用。第三项为真时用圆括号：`index_list($d, $s, paren)`
    /// （MLIR 的 `Delimiter::Paren`）
    IndexList(String, String, bool),
    /// `async($token, $deps)`：gpu 的异步前缀 `async [%d0, ..]`（令牌结果存在时写 `async`，有依赖时写 `[..]`），
    /// 空格与 mlir-opt 一致（两者都没有时什么都不写，前面的空格照样补）
    Async(String, String),
    /// `shape($shape, $elem)` 这类：一条指令读写几个字段（[`FILLS`]），只用于类型、属性。读是 `Cursor` 上的同名函数，依次给出各字段；
    /// 写是 `Printer` 上的同名函数。第二项为真的写成 `ref($x)`：前面已经读到的字段，只供参考
    Fill(String, Vec<(String, bool)>),
    /// `struct(..)`：各项写成 `名字 = 值`；`struct(params)` 是全部字段，这里为空
    Struct(Vec<(String, Elem)>),
}

/// 填几个字段的指令；第二项是它开头的文字，可选组据此判断有没有
pub const FILLS: [(&str, Option<&str>); 25] = [
    // 各方言共用
    ("shape", None),
    ("ints", Some("[")),
    ("dyn_int", None),
    ("typed_int", None),
    ("sized_int", None),
    ("range", Some("<")),
    ("float", None),
    ("floats", None),
    ("float_type", None),
    ("untyped", None),
    ("sparse_map", None),
    ("string_attr", Some("\"")),
    ("dict_attr", None),
    // 方言自己的
    ("block_tdesc", Some("#xegpu.block_tdesc_attr")),
    ("di_ops", Some("[")),
    ("dl_entries", None),
    ("levels", None),
    ("llvm_args", Some("(")),
    ("llvm_body", None),
    ("llvm_params", Some(",")),
    ("llvm_result", None),
    ("llvm_type", None),
    ("quant_blocks", Some("{")),
    ("quant_params", None),
    ("quant_storage", None),
];

/// 解析整个格式字符串
pub fn parse(src: &str) -> Result<Vec<Elem>, String> {
    let (elems, rest) = list(src)?;
    if !rest.trim().is_empty() {
        return Err(format!("format: unexpected `{rest}`"));
    }
    Ok(elems)
}

fn var(s: &str) -> Result<(String, &str), String> {
    let s = s.trim_start().strip_prefix('$').ok_or_else(|| format!("format: expected `$name` at `{s}`"))?;
    let end = s.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(s.len());
    if end == 0 {
        return Err(format!("format: `$` without a name at `${s}`"));
    }
    Ok((s[..end].to_string(), &s[end..]))
}

fn close(s: &str, c: char) -> Result<&str, String> {
    s.trim_start().strip_prefix(c).ok_or_else(|| format!("format: expected `{c}`"))
}

fn list(mut rest: &str) -> Result<(Vec<Elem>, &str), String> {
    let mut out = Vec::new();
    loop {
        rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix("custom<") {
            let (elem, tail) = custom(after)?;
            out.push(elem);
            rest = tail.strip_prefix('^').unwrap_or(tail);
            continue;
        }
        if let Some(after) = rest.strip_prefix("oilist(").or_else(|| rest.strip_prefix("oilist (")) {
            let (elem, tail) = oilist(after)?;
            out.push(elem);
            rest = tail;
            continue;
        }
        let (elem, tail) = match rest.chars().next() {
            None | Some(')') | Some('|') => return Ok((out, rest)),
            Some('`') => {
                let end = rest[1..].find('`').ok_or("format: unterminated literal")?;
                (Elem::Lit(rest[1..=end].to_string()), &rest[end + 2..])
            }
            Some('$') => {
                let (name, tail) = var(rest)?;
                (Elem::Var(name), tail.strip_prefix('^').unwrap_or(tail))
            }
            Some('(') => {
                let (elems, tail) = list(&rest[1..])?;
                let a = anchor(&rest[1..]).ok_or("format: a group needs an anchor `$x^`")?;
                let after_close = tail.strip_prefix(')').map(str::trim_start);
                if let Some(other) = after_close.and_then(|t| t.strip_prefix(':')).map(str::trim_start).and_then(|t| t.strip_prefix('(')) {
                    let (other, tail) = list(other)?;
                    (Elem::Either { anchor: a, then: elems, other }, tail.strip_prefix(")?").ok_or("format: an alternative must end with `)?`")?)
                } else {
                    (Elem::Group { anchor: a, elems }, tail.strip_prefix(")?").ok_or("format: a group must end with `)?`")?)
                }
            }
            _ if rest.starts_with("operands") && !rest["operands".len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_') => {
                (Elem::Operands(Vec::new()), &rest["operands".len()..])
            }
            _ if rest.starts_with("regions") && !rest["regions".len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_') => {
                (Elem::Regions(Vec::new()), &rest["regions".len()..])
            }
            _ if rest.starts_with("attr-dict-with-keyword") => (Elem::AttrDict(true), &rest["attr-dict-with-keyword".len()..]),
            _ if rest.starts_with("attr-dict") => (Elem::AttrDict(false), &rest["attr-dict".len()..]),
            _ if rest.starts_with("prop-dict") => (Elem::PropDict, &rest["prop-dict".len()..]),
            _ if rest.starts_with("index_list(") => {
                let (d, tail) = var(&rest["index_list(".len()..])?;
                let tail = close(tail, ',')?;
                let (st, tail) = var(tail)?;
                let (paren, tail) = match tail.trim_start().strip_prefix(',') {
                    Some(t) => (true, t.trim_start().strip_prefix("paren").ok_or("format: index_list: the third argument is `paren`")?),
                    None => (false, tail),
                };
                // `index_list(..)^`：可选组的锚点是静态数组（`anchor` 取最后一个 `$`）
                let tail = close(tail, ')')?;
                (Elem::IndexList(d, st, paren), tail.trim_start().strip_prefix('^').unwrap_or(tail))
            }
            _ if let Some(tail) = rest.strip_prefix("struct(") => {
                let end = close_paren(tail).ok_or("format: `struct(` without `)`")?;
                let entries = if tail[..end].trim() == "params" { Vec::new() } else { pieces(&tail[..end]).into_iter().map(entry).collect::<Result<_, _>>()? };
                let tail = &tail[end + 1..];
                (Elem::Struct(entries), tail.strip_prefix('^').unwrap_or(tail))
            }
            _ if let Some((name, tail)) = FILLS.iter().find_map(|(n, _)| Some((*n, rest.strip_prefix(n)?.strip_prefix('(')?))) => {
                let end = close_paren(tail).ok_or_else(|| format!("format: `{name}(` without `)`"))?;
                let mut args = Vec::new();
                for piece in pieces(&tail[..end]) {
                    let piece = piece.trim();
                    let inner = piece.strip_prefix("ref(").and_then(|p| p.strip_suffix(')'));
                    let (n, left) = var(inner.unwrap_or(piece))?;
                    if !left.trim().is_empty() {
                        return Err(format!("format: `{name}`: `{piece}` is not `$x` or `ref($x)`"));
                    }
                    args.push((n, inner.is_some()));
                }
                let tail = &tail[end + 1..];
                (Elem::Fill(name.to_string(), args), tail.strip_prefix('^').unwrap_or(tail))
            }
            _ if rest.starts_with("async(") => {
                let (tok, tail) = var(&rest["async(".len()..])?;
                let tail = close(tail, ',')?;
                let (deps, tail) = var(tail)?;
                (Elem::Async(tok, deps), close(tail, ')')?)
            }
            _ if rest.starts_with("ref(") => {
                let (mut inner, tail) = list(&rest["ref(".len()..])?;
                let (Some(elem), true) = (inner.pop(), inner.is_empty()) else { return Err("format: `ref(...)` takes one element".into()) };
                (elem, close(tail, ')')?)
            }
            _ if rest.starts_with("qualified(") => {
                let (mut inner, tail) = list(&rest["qualified(".len()..])?;
                let (Some(elem), true) = (inner.pop(), inner.is_empty()) else { return Err("format: `qualified(...)` takes one element".into()) };
                let elem = match elem {
                    Elem::TypeOf(n, _) => Elem::TypeOf(n, true),
                    Elem::Var(n) => Elem::QVar(n),
                    e => e,
                };
                let tail = close(tail, ')')?;
                (elem, tail.strip_prefix('^').unwrap_or(tail))
            }
            // `type(operands)` / `type(results)`：全部 operand / 结果的类型，留到 `whole` 按字段展开
            _ if let Some(kw) = ["operands", "results"].into_iter().find(|kw| rest["type(".len().min(rest.len())..].trim_start().starts_with(kw) && rest.starts_with("type(")) => {
                let tail = close(&rest["type(".len()..].trim_start()[kw.len()..], ')')?;
                (Elem::TypeList(vec![kw.to_string()]), tail.strip_prefix('^').unwrap_or(tail))
            }
            _ if rest.starts_with("type(") => {
                let (name, mut tail) = var(&rest["type(".len()..])?;
                let mut names = vec![name];
                while let Some(more) = tail.trim_start().strip_prefix(',') {
                    let (n, t) = var(more)?;
                    names.push(n);
                    tail = t;
                }
                let tail = close(tail, ')')?;
                let elem = if names.len() == 1 { Elem::TypeOf(names.pop().unwrap_or_default(), false) } else { Elem::TypeList(names) };
                (elem, tail.strip_prefix('^').unwrap_or(tail))
            }
            _ if rest.starts_with("functional-type(") => {
                let (a, tail) = side(&rest["functional-type(".len()..], ',')?;
                let (b, tail) = side(close(tail, ',')?, ')')?;
                (Elem::FnType(a, b), close(tail, ')')?)
            }
            _ => return Err(format!("format: unexpected `{rest}`")),
        };
        out.push(elem);
        rest = tail;
    }
}

/// `functional-type` 的一边：变量列表，直到 `end`（可以为空）
fn side(mut s: &str, end: char) -> Result<(Vec<String>, &str), String> {
    let mut names = Vec::new();
    if s.trim_start().starts_with(end) {
        return Ok((names, s.trim_start()));
    }
    // `operands` / `results`：整个 op 的全部 operand / 结果，留到 `expand` 按字段展开
    for kw in ["operands", "results"] {
        if let Some(tail) = s.trim_start().strip_prefix(kw)
            && tail.trim_start().starts_with(end)
        {
            return Ok((vec![kw.to_string()], tail.trim_start()));
        }
    }
    loop {
        let (n, tail) = var(s)?;
        names.push(n);
        s = tail.trim_start();
        if s.starts_with(end) {
            return Ok((names, s));
        }
    }
}

fn oilist(mut rest: &str) -> Result<(Elem, &str), String> {
    let mut clauses = Vec::new();
    loop {
        let (elems, tail) = list(rest)?;
        let a = names(&elems).into_iter().next().ok_or("format: oilist: a clause without a variable")?;
        clauses.push(Elem::Group { anchor: a, elems });
        let tail = tail.trim_start();
        match tail.strip_prefix('|') {
            Some(next) => rest = next,
            None => return Ok((Elem::OiList(clauses), tail.strip_prefix(')').ok_or("format: oilist: expected `)`")?)),
        }
    }
}

fn custom(after: &str) -> Result<(Elem, &str), String> {
    let (name, tail) = after.split_once('>').ok_or("format: `custom<` without its `>`")?;
    let tail = tail.trim_start().strip_prefix('(').ok_or_else(|| format!("format: `custom<{name}>` without `(`"))?;
    let end = close_paren(tail).ok_or_else(|| format!("format: `custom<{name}>(` without `)`"))?;
    let mut args = Vec::new();
    for piece in pieces(&tail[..end]) {
        // 原样传给手写函数的文本（`"{}"`、分隔符）
        if let Some(text) = piece.trim().strip_prefix('"').and_then(|t| t.strip_suffix('"')) {
            args.push(Elem::Lit(text.to_string()));
            continue;
        }
        let (mut elems, rest) = list(piece)?;
        match (elems.pop(), elems.is_empty() && rest.trim().is_empty()) {
            (Some(e), true) => args.push(e),
            _ => return Err(format!("format: `custom<{name}>`: `{piece}` is not one element")),
        }
    }
    Ok((Elem::Custom { name: name.to_string(), args }, &tail[end + 1..]))
}

/// 同层的第一个 `)`
pub fn close_paren(s: &str) -> Option<usize> {
    let (mut depth, mut lit) = (0i32, false);
    for (i, c) in s.char_indices() {
        match c {
            '`' => lit = !lit,
            _ if lit => {}
            '(' => depth += 1,
            ')' if depth == 0 => return Some(i),
            ')' => depth -= 1,
            _ => {}
        }
    }
    None
}

/// 按同层逗号切开 `custom<..>(..)` 的参数
pub fn pieces(s: &str) -> Vec<&str> {
    let (mut depth, mut lit, mut quoted, mut from) = (0i32, false, false, 0);
    let mut out = Vec::new();
    for (i, c) in s.char_indices() {
        match c {
            '`' if !quoted => lit = !lit,
            '"' if !lit => quoted = !quoted,
            _ if lit || quoted => {}
            '(' | '<' => depth += 1,
            ')' | '>' => depth -= 1,
            ',' if depth == 0 => {
                out.push(&s[from..i]);
                from = i + 1;
            }
            _ => {}
        }
    }
    if !s[from..].trim().is_empty() {
        out.push(&s[from..]);
    }
    out
}

/// 可选组的锚点：组内同层 `^` 之前的变量（`type($x)^` 为 `x`）
fn anchor(group: &str) -> Option<String> {
    let (mut depth, mut quoted) = (0usize, false);
    for (i, c) in group.char_indices() {
        match c {
            '`' => quoted = !quoted,
            _ if quoted => {}
            '(' => depth += 1,
            ')' if depth == 0 => return None,
            ')' => depth -= 1,
            '^' if depth == 0 => {
                let pre = group[..i].trim_end_matches(')');
                // `struct(params)^`：锚点是全部字段
                return pre.rfind('$').map(|s| pre[s + 1..].to_string()).or_else(|| pre.ends_with("struct(params").then(|| "params".into()));
            }
            _ => {}
        }
    }
    None
}

/// `struct(..)` 里的一项：`$x`、`名字 = 指令(..)`
fn entry(piece: &str) -> Result<(String, Elem), String> {
    let (key, value) = match piece.split_once('=') {
        Some((k, v)) => (Some(k.trim()), v),
        None => (None, piece),
    };
    let elems = parse(value)?;
    match (&elems[..], key) {
        ([Elem::Var(n)], None) => Ok((n.clone(), Elem::Var(n.clone()))),
        ([f @ Elem::Fill(..)], Some(k)) => Ok((k.to_owned(), f.clone())),
        _ => Err(format!("format: struct(..) 的一项写成 `$x` 或 `名字 = 指令(..)`，不是 `{}`", piece.trim())),
    }
}

/// `elems` 中（含嵌套）出现的变量名
pub fn names(elems: &[Elem]) -> Vec<String> {
    let mut out = Vec::new();
    collect(elems, &mut out);
    out
}

fn collect(elems: &[Elem], out: &mut Vec<String>) {
    for e in elems {
        match e {
            Elem::Var(n) | Elem::QVar(n) => out.push(n.clone()),
            Elem::Operands(ns) | Elem::Regions(ns) => out.extend(ns.iter().cloned()),
            Elem::Fill(_, args) => out.extend(args.iter().filter(|a| !a.1).map(|a| a.0.clone())),
            Elem::Struct(entries) => entries.iter().for_each(|e| collect(core::slice::from_ref(&e.1), out)),
            Elem::Async(a, b) | Elem::IndexList(a, b, _) => out.extend([a.clone(), b.clone()]),
            Elem::Group { elems, .. } | Elem::Custom { args: elems, .. } | Elem::OiList(elems) => collect(elems, out),
            Elem::Either { then, other, .. } => {
                collect(then, out);
                collect(other, out);
            }
            _ => {}
        }
    }
}


// ---- 代码生成 ----

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, LitStr};

use super::{spec, Arity, Field, Infer, Role, Schema};

/// 生成 `IRParse` 与 `IRPrint`
/// `functional-type(operands, results)`：`operands` / `results` 换成全部 operand / 结果字段（声明次序）
fn whole(elems: &mut [Elem], s: &Schema) {
    let all = |side: &mut Vec<String>, kw: &str, pick: fn(&Role) -> bool| {
        if side.len() == 1 && side[0] == kw {
            *side = s.fields.iter().filter(|f| pick(&f.role)).map(|f| f.name.clone()).collect();
        }
    };
    for e in elems {
        match e {
            Elem::FnType(ins, outs) => {
                all(ins, "operands", |r| matches!(r, Role::Operand { .. }));
                all(outs, "results", |r| matches!(r, Role::Result { .. }));
            }
            Elem::TypeList(ns) => {
                all(ns, "operands", |r| matches!(r, Role::Operand { .. }));
                all(ns, "results", |r| matches!(r, Role::Result { .. }));
            }
            Elem::Operands(ns) => *ns = s.fields.iter().filter(|f| matches!(f.role, Role::Operand { .. })).map(|f| f.name.clone()).collect(),
            Elem::Regions(ns) => *ns = s.fields.iter().filter(|f| matches!(f.role, Role::Region)).map(|f| f.name.clone()).collect(),
            Elem::Group { elems, .. } | Elem::OiList(elems) => whole(elems, s),
            Elem::Either { then, other, .. } => {
                whole(then, s);
                whole(other, s);
            }
            _ => {}
        }
    }
}

pub fn expand(s: &Schema, lit: &LitStr) -> syn::Result<TokenStream> {
    let root = &s.root;
    let err = |m: String| Error::new(lit.span(), format!("{}: {m}", s.op));
    let mut elems = parse(&lit.value()).map_err(err)?;
    whole(&mut elems, s);
    for n in names(&elems) {
        if s.field(&n).is_none() {
            return Err(err(format!("format 中的 `${n}` 不是字段")));
        }
    }
    let g = Gen { s, err: &err, mentioned: names(&elems), elems: elems.clone() };
    let parse_body = g.parse_elems(&elems, None)?;
    let mut st = Space { space: true, punct: false };
    let print_body = g.print_elems(&elems, &mut st)?;
    let ident = &s.ident;
    // 先把每个属性置为“缺席”时的值（含缺省值），读到的再覆盖
    let prop_init: Vec<TokenStream> = s
        .props()
        .map(|f| {
            let (id, ty, sp) = (&f.ident, &f.ty, spec(root, f));
            quote!(__op.#id = <#ty as #root::PropValue>::absent(ssa.ctx(), &#sp);)
        })
        .collect();
    let typed = g.typed();
    let infer = g.infer();
    // 宏合成的类型变量：读时的局部变量
    let virt_init: Vec<TokenStream> = s
        .fields
        .iter()
        .filter(|f| matches!(f.role, Role::TypeVar))
        .map(|f| {
            let (id, ty) = (&f.ident, &f.ty);
            quote!(let mut #id: #ty = ::core::default::Default::default();)
        })
        .collect();
    let names_fn = if s.has_names {
        quote! {
            const RESULT_NAMES: ::core::option::Option<#root::ResultNamesFn<Self>> = ::core::option::Option::Some(Self::__result_names);
        }
    } else {
        quote!()
    };
    Ok(quote! {
        impl<'a> #root::IRParse<'a> for #ident {
            #[allow(unused_variables, unused_mut)]
            fn ir_parse(ctx: &#root::Context, ssa: &mut #root::StaticSingleAssignment<'_>, p: &mut #root::Cursor<'_, 'a>) -> ::core::result::Result<Self, #root::ParseError> {
                let mut __op = <Self as ::core::default::Default>::default();
                #(#virt_init)*
                #(#prop_init)*
                #parse_body
                #infer
                #typed
                ::core::result::Result::Ok(__op)
            }
        }

        impl #root::IRPrint for #ident {
            #[allow(unused_variables, unused_mut)]
            fn ir_print(&self, ctx: &#root::Context, ssa: &#root::StaticSingleAssignment<'_>, p: &#root::Printer<'_>) -> ::std::string::String {
                let mut out = ::std::string::String::new();
                #print_body
                out
            }

            #names_fn
        }
    })
}

/// 打印时的空格状态（MLIR OpFormatGen 的 `shouldEmitSpace` / `lastWasPunctuation`），在编译期跟踪
#[derive(Clone, Copy)]
struct Space {
    space: bool,
    punct: bool,
}

/// MLIR 的 `shouldEmitSpaceBefore`
pub(crate) fn space_before(value: &str, last_punct: bool) -> bool {
    if value.len() != 1 && value != "->" {
        return true;
    }
    let c = value.chars().next().unwrap_or(' ');
    if last_punct { !">)}],".contains(c) } else { !"<>(){}[],".contains(c) }
}

struct Gen<'s> {
    s: &'s Schema,
    err: &'s dyn Fn(String) -> Error,
    /// format 中出现过的变量名（attr-dict 里不再打印这些属性）
    mentioned: Vec<String>,
    /// 格式元素
    elems: Vec<Elem>,
}

fn is_bool(ty: &syn::Type) -> bool {
    matches!(ty, syn::Type::Path(p) if p.path.is_ident("bool"))
}

impl Gen<'_> {
    /// 读的时候字段 `id` 所在的位置：结构体字段是 `__op.id`，宏合成的类型变量是同名局部变量
    fn at(&self, id: &syn::Ident) -> TokenStream {
        match self.s.by_ident(id) {
            Some(f) if matches!(f.role, Role::TypeVar) => quote!(#id),
            _ => quote!(__op.#id),
        }
    }

    /// 刚读完、放在 `list` 末尾的 region：有隐式终结符时补上
    fn close_last(&self, list: TokenStream) -> TokenStream {
        match &self.s.terminator {
            Some(t) => quote! {
                if let ::core::option::Option::Some(&__r) = #list.last() {
                    p.close_region(ssa, __r, #t);
                }
            },
            None => quote!(),
        }
    }

    /// 写一个 region（入口块参数照写）；有隐式终结符时省掉不带 operand 的终结符
    fn show_region(&self, r: TokenStream) -> TokenStream {
        match &self.s.terminator {
            Some(t) => quote!(p.region_eliding(ctx, ssa, #r, true, #t)),
            None => quote!(p.region(ctx, ssa, #r, true)),
        }
    }

    /// 属性字典里一项按名字落到属性字段（attr-dict 与 prop-dict 共用）
    fn prop_arms(&self) -> Vec<TokenStream> {
        let root = &self.s.root;
        self.s
            .props()
            .map(|f| {
                let (id, ty, sp) = (&f.ident, &f.ty, spec(root, f));
                let Role::Prop { name, .. } = &f.role else { unreachable!() };
                quote! {
                    #name => {
                        __op.#id = <#ty as #root::PropValue>::from_attr(ssa.ctx(), ::core::option::Option::Some(__v), &#sp)
                            .map_err(|()| #root::ParseError::new(p.pos(), ::std::format!("bad attribute `{}`", #name)))?;
                    }
                }
            })
            .collect()
    }

    /// 格式里没写到、且不是缺省值的属性字段，推进 `__all`
    fn extra_props(&self) -> Vec<TokenStream> {
        let root = &self.s.root;
        self.s
            .props()
            .filter(|f| !self.mentioned.contains(&f.name))
            .map(|f| {
                let (id, ty, sp) = (&f.ident, &f.ty, spec(root, f));
                quote! {
                    if <#ty as #root::PropValue>::present(&self.#id, ssa.ctx(), &#sp)
                        && let ::core::option::Option::Some(a) = <#ty as #root::PropValue>::to_attr(&self.#id, ssa.ctx(), &#sp)
                    {
                        __all.push((ssa.ctx().sym(#sp.name), a));
                    }
                }
            })
            .collect()
    }

    fn field(&self, n: &str) -> syn::Result<&Field> {
        self.s.field(n).ok_or_else(|| (self.err)(format!("`${n}` 不是字段")))
    }

    // ---- 解析 ----

    fn parse_elems(&self, elems: &[Elem], after: Option<&Elem>) -> syn::Result<TokenStream> {
        let mut out = TokenStream::new();
        for (i, e) in elems.iter().enumerate() {
            let next = elems.get(i + 1).or(after);
            // 紧贴在 `` `` `` 之后的字面量（`$m `` `x` `` $n` 读 `16x16`）：按原文匹配，不要求是独立的关键字
            if let (Elem::Lit(l), Some(Elem::Lit(prev))) = (e, i.checked_sub(1).map(|j| &elems[j]))
                && prev.is_empty()
                && !l.trim().is_empty()
            {
                out.extend(quote!(p.expect(#l)?;));
                continue;
            }
            out.extend(self.parse_elem(e, next)?);
        }
        Ok(out)
    }

    fn parse_elem(&self, e: &Elem, next: Option<&Elem>) -> syn::Result<TokenStream> {
        let root = &self.s.root;
        Ok(match e {
            Elem::Lit(l) if l.trim().is_empty() || l == "\\n" => quote!(),
            Elem::Lit(l) => quote!(p.expect_lit(#l)?;),
            Elem::Var(n) | Elem::QVar(n) => self.parse_var(self.field(n)?, next)?,
            Elem::TypeOf(n, _) => self.parse_type(self.field(n)?)?,
            // 全部 operand：整列读完再按各字段的个数分（可变组平分）
            Elem::Operands(ns) => {
                let fs: Vec<&Field> = ns.iter().map(|n| self.field(n)).collect::<syn::Result<_>>()?;
                let arities = fs.iter().map(|f| f.arity.tokens(root));
                let assigns = fs.iter().enumerate().map(|(k, f)| {
                    let id = &f.ident;
                    match f.arity {
                        Arity::One => quote!(__op.#id = __vs[__r[#k].0];),
                        Arity::Optional => quote!(__op.#id = __vs[__r[#k].0..__r[#k].1].first().copied();),
                        Arity::Variadic => quote!(__op.#id = __vs[__r[#k].0..__r[#k].1].to_vec();),
                    }
                });
                quote! {
                    let __vs = p.values(ssa)?;
                    let ::core::option::Option::Some(__r) = #root::Operation::split_groups(__vs.len(), &[#(#arities),*], ::core::option::Option::None) else {
                        return p.err("cannot split the operand list among its groups");
                    };
                    #(#assigns)*
                }
            }
            // 全部 region：逗号分隔读完，单个的字段各取一个，变长的字段拿走其余的
            Elem::Regions(ns) => {
                let fs: Vec<&Field> = ns.iter().map(|n| self.field(n)).collect::<syn::Result<_>>()?;
                let fixed = fs.iter().filter(|f| f.arity == Arity::One).count();
                let assigns = fs.iter().map(|f| {
                    let id = &f.ident;
                    match f.arity {
                        Arity::One => quote! {
                            __op.#id = __rs.get(__at).copied().unwrap_or_default();
                            __at += 1;
                        },
                        _ => quote! {
                            __op.#id = __rs.iter().skip(__at).take(__rest).copied().collect();
                            __at += __rest;
                        },
                    }
                });
                let close_last = self.close_last(quote!(__rs));
                quote! {
                    let mut __rs = ::std::vec::Vec::new();
                    loop {
                        p.ws();
                        if p.peek() != ::core::option::Option::Some(b'{') {
                            break;
                        }
                        __rs.push(p.region(ctx, ssa)?);
                        #close_last
                        if !p.eat(",") {
                            break;
                        }
                    }
                    if __rs.len() < #fixed {
                        return p.err("expected a region");
                    }
                    let __rest = __rs.len() - #fixed;
                    let mut __at = 0usize;
                    #(#assigns)*
                    let _ = (__at, __rest);
                }
            }
            Elem::TypeList(ns) => {
                // 几个分组的类型合成一个列表：各组都是单个值时逐个读；有可变组时整列读完再按
                // `split_groups` 分（可变组平分，同 MLIR 的 `SameVariadicResultSize`）
                let targets: Vec<&Field> = ns.iter().map(|n| self.type_target(self.field(n)?)).collect::<syn::Result<_>>()?;
                if targets.iter().any(|t| t.arity != Arity::One) {
                    let arities = targets.iter().map(|t| t.arity.tokens(root));
                    let assigns = targets.iter().enumerate().map(|(k, t)| {
                        let id = self.at(&t.ident);
                                let take = quote!(__ts[__r[#k].0..__r[#k].1].iter().copied());
                        match t.arity {
                            Arity::Variadic => quote!(#id = #take.collect();),
                            Arity::Optional => quote!(#id = #take.next();),
                            Arity::One => quote!(#id = #take.next().unwrap_or_default();),
                        }
                    });
                    return Ok(quote! {
                        let __ts = p.types()?;
                        let ::core::option::Option::Some(__r) = #root::Operation::split_groups(__ts.len(), &[#(#arities),*], ::core::option::Option::None) else {
                            return p.err("cannot split the type list among its groups");
                        };
                        #(#assigns)*
                    });
                }
                let mut out = quote!();
                for (k, n) in ns.iter().enumerate() {
                    if k > 0 {
                        out.extend(quote!(p.expect(",")?;));
                    }
                    out.extend(self.parse_type(self.field(n)?)?);
                }
                out
            }
            Elem::FnType(ins, outs) => {
                let assign_in = self.assign_types(ins, quote!(__fn.0))?;
                let assign_out = self.assign_types(outs, quote!(__fn.1))?;
                quote! {
                    let __fn = p.fn_ty()?;
                    #assign_in
                    #assign_out
                }
            }
            Elem::AttrDict(kw) => {
                let read = if *kw { quote!(p.opt_attributes()?) } else { quote!(p.opt_dict()?) };
                let arms = self.prop_arms();
                quote! {
                    for (__n, __v) in #read {
                        match ssa.ctx().sym_str(__n) {
                            #(#arms)*
                            _ => __op.attrs.push((__n, __v)),
                        }
                    }
                }
            }
            Elem::Group { anchor, elems } => {
                let ahead = match self.typed_group(anchor, elems) {
                    Some(present) => present,
                    None => self.ahead(elems)?,
                };
                let then = self.parse_elems(elems, next)?;
                quote! {
                    if #ahead {
                        #then
                    }
                }
            }
            Elem::Either { then, other, .. } => {
                let ahead = self.ahead(then)?;
                let a = self.parse_elems(then, next)?;
                let b = self.parse_elems(other, next)?;
                quote! {
                    if #ahead { #a } else { #b }
                }
            }
            Elem::IndexList(d, st, paren) => {
                let optional = super::wrapped(&self.field(st)?.ty, "Option").is_some();
                let (d, st) = (&self.field(d)?.ident, &self.field(st)?.ident);
                let (open, shut) = if *paren { ("(", ")") } else { ("[", "]") };
                // 静态数组可以是可选属性（`OptionalAttr<DenseI64ArrayAttr>`，作可选组的锚点）
                let set = if optional { quote!(__op.#st = ::core::option::Option::Some(__s);) } else { quote!(__op.#st = __s;) };
                quote! {
                    let (__d, __s) = p.index_list(ssa, #open, #shut)?;
                    __op.#d = __d;
                    #set
                }
            }
            Elem::Fill(n, _) => return Err((self.err)(format!("`{n}(..)` 只用于类型、属性"))),
            Elem::Struct(_) => return Err((self.err)("`struct(..)` 只用于类型、属性".into())),
            Elem::Async(tok, deps) => {
                let set = self.parse_var(self.field(tok)?, None)?;
                let d = &self.field(deps)?.ident;
                quote! {
                    if p.eat_kw("async") {
                        #set
                    }
                    if p.eat("[") {
                        __op.#d = p.list("]", |p| p.value(ssa))?;
                    }
                }
            }
            // `<{name = value, ..}>`：可省；读到的项按名字落到属性字段，不认识的报错（MLIR 同）
            Elem::PropDict => {
                let arms = self.prop_arms();
                quote! {
                    if p.at_lit("<") {
                        p.expect("<")?;
                        for (__n, __v) in p.opt_dict()? {
                            match ssa.ctx().sym_str(__n) {
                                #(#arms)*
                                __n => return p.err(::std::format!("unknown property `{__n}`")),
                            }
                        }
                        p.expect(">")?;
                    }
                }
            }
            Elem::Custom { name, .. } => return Err((self.err)(format!("`custom<{name}>` 尚未支持"))),
            Elem::OiList(clauses) => {
                // 子句次序任意、各至多一次：反复找下一个出现的子句
                let mut arms = Vec::new();
                for (k, c) in clauses.iter().enumerate() {
                    let Elem::Group { elems, .. } = c else { continue };
                    let ahead = self.ahead(elems)?;
                    let body = self.parse_elems(elems, None)?;
                    arms.push(quote! {
                        if !__seen[#k] && #ahead {
                            __seen[#k] = true;
                            #body
                            continue;
                        }
                    });
                }
                let n = clauses.len();
                quote! {
                    let mut __seen = [false; #n];
                    loop {
                        #(#arms)*
                        break;
                    }
                }
            }
        })
    }

    fn parse_var(&self, f: &Field, next: Option<&Elem>) -> syn::Result<TokenStream> {
        let root = &self.s.root;
        let id = &f.ident;
        Ok(match (&f.role, f.arity) {
            (Role::Operand { .. }, Arity::One) => quote!(__op.#id = p.value(ssa)?;),
            (Role::Operand { .. }, Arity::Optional) => quote! {
                p.ws();
                if p.peek() == ::core::option::Option::Some(b'%') {
                    __op.#id = ::core::option::Option::Some(p.value(ssa)?);
                }
            },
            // 变长 operand：读到不再是 `%` 为止；后面紧跟 `,` 字面量时只读一个（MLIR 的行为）
            (Role::Operand { .. }, Arity::Variadic) => {
                if matches!(next, Some(Elem::Lit(l)) if l == ",") {
                    quote! {
                        p.ws();
                        if p.peek() == ::core::option::Option::Some(b'%') {
                            __op.#id.push(p.value(ssa)?);
                        }
                    }
                } else {
                    quote!(__op.#id = p.values(ssa)?;)
                }
            }
            (Role::Prop { .. }, _) => {
                // 后面（隔着 attr-dict / 空白）紧跟 `:`：裸读，不吞掉那个 `:`
                let bare = {
                    let mut it = next.into_iter();
                    matches!(it.next(), Some(Elem::Lit(l)) if l == ":")
                } || self.followed_by_colon(&f.name);
                let (ty, sp) = (&f.ty, spec(root, f));
                if bare {
                    quote!(__op.#id = p.bare(|p| <#ty as #root::PropValue>::parse(p, &#sp))?;)
                } else {
                    quote!(__op.#id = <#ty as #root::PropValue>::parse(p, &#sp)?;)
                }
            }
            (Role::Region, Arity::One) if let Some(t) = &self.s.terminator => quote! {
                __op.#id = p.region(ctx, ssa)?;
                p.close_region(ssa, __op.#id, #t);
            },
            (Role::Region, Arity::One) if self.s.single_block => quote! {
                __op.#id = p.region(ctx, ssa)?;
                if ssa.region(__op.#id).blocks().is_empty() {
                    ssa.region_mut(__op.#id).add_block();
                }
            },
            (Role::Region, Arity::One) => quote!(__op.#id = p.region(ctx, ssa)?;),
            (Role::Region, _) => {
                let close_last = self.close_last(quote!(__op.#id));
                quote! {
                    loop {
                        p.ws();
                        if p.peek() != ::core::option::Option::Some(b'{') {
                            break;
                        }
                        __op.#id.push(p.region(ctx, ssa)?);
                        #close_last
                        if !p.eat(",") {
                            break;
                        }
                    }
                }
            }
            (Role::Successor, Arity::One) => quote!(__op.#id = p.successor(ssa)?;),
            (Role::Successor, _) => quote! {
                loop {
                    p.ws();
                    if p.peek() != ::core::option::Option::Some(b'^') {
                        break;
                    }
                    __op.#id.push(p.successor(ssa)?);
                    if !p.eat(",") {
                        break;
                    }
                }
            },
            // 可有可无的结果作可选组的锚点：读到即“存在”，类型由 `#[dtype(is = ..)]` 补
            (Role::Result { .. }, Arity::Optional) => quote!(__op.#id = ::core::option::Option::Some(::core::default::Default::default());),
            (Role::Result { .. }, Arity::Variadic) => quote!(__op.#id.push(::core::default::Default::default());),
            _ => return Err((self.err)(format!("`${}` 不能直接出现在 format 中（用 type(${})）", f.name, f.name))),
        })
    }

    /// `type($x)`：读到的类型放进 `x` 的类型变量（operand）或 `x` 本身（结果 / 类型变量）
    fn parse_type(&self, f: &Field) -> syn::Result<TokenStream> {
        let root = &self.s.root;
        // 寄存器 operand（`#[dtype(reg = ..)]`，SPEC 6.8.1）没有类型变量：读到的类型直接给值
        if let Role::Operand { var } = &f.role
            && var.as_ref().is_none_or(|v| self.s.by_ident(v).is_none())
        {
            let oid = &f.ident;
            return Ok(match f.arity {
                Arity::One => quote!({ let t = p.ty()?; p.typed(ssa, __op.#oid, t); }),
                Arity::Optional => quote!(if let ::core::option::Option::Some(v) = __op.#oid { let t = p.ty()?; p.typed(ssa, v, t); }),
                Arity::Variadic => quote! {
                    for k in 0..__op.#oid.len() {
                        if k > 0 {
                            p.expect(",")?;
                        }
                        let t = p.ty()?;
                        p.typed(ssa, __op.#oid[k], t);
                    }
                },
            });
        }
        // 寄存器类型的结果：经 `Reg` 就地转换
        if f.reg {
            let (id, ty, msg) = (&f.ident, super::arity_of(&f.ty).1, format!("`${}` 的类型不是寄存器", f.name));
            let one = quote! {
                match <#ty as #root::Reg>::from_type(ssa.ctx(), p.ty()?) {
                    ::core::result::Result::Ok(r) => r,
                    ::core::result::Result::Err(()) => return p.err(#msg),
                }
            };
            return Ok(match f.arity {
                Arity::One => quote!(__op.#id = #one;),
                Arity::Optional => quote!(__op.#id = ::core::option::Option::Some(#one);),
                Arity::Variadic => quote! {
                    loop {
                        __op.#id.push(#one);
                        if !p.eat(",") {
                            break;
                        }
                    }
                },
            });
        }
        let target = self.type_target(f)?;
        let id = self.at(&target.ident);
        // 变长 operand 共用一个类型变量：文本里每个 operand 各写一次类型，按个数读，取第一个
        if let (Role::Operand { .. }, Arity::Variadic, Arity::One) = (&f.role, f.arity, target.arity) {
            let oid = &f.ident;
            return Ok(quote! {
                for k in 0..__op.#oid.len() {
                    if k > 0 {
                        p.expect(",")?;
                    }
                    let t = p.ty()?;
                    if k == 0 {
                        #id = t;
                    }
                }
            });
        }
        // `#[dtype(stripped = T)]`：省掉方言前缀的写法
        let read = match &f.stripped {
            Some(t) => quote!(p.ty_stripped::<#t>()),
            None => quote!(p.ty()),
        };
        Ok(match target.arity {
            Arity::One => quote!(#id = #read?;),
            Arity::Optional => quote!(#id = ::core::option::Option::Some(#read?);),
            Arity::Variadic => {
                // 变长：个数跟着对应 operand 的个数（operand 已先读到时）；否则读逗号分隔的列表
                let count = match &f.role {
                    Role::Operand { .. } => {
                        let oid = &f.ident;
                        quote!(::core::option::Option::Some(__op.#oid.len()))
                    }
                    _ => quote!(::core::option::Option::None),
                };
                quote! {
                    #id = match #count {
                        ::core::option::Option::Some(0) => ::std::vec::Vec::new(),
                        ::core::option::Option::Some(n) => {
                            let mut v = ::std::vec::Vec::with_capacity(n);
                            for k in 0..n {
                                if k > 0 {
                                    p.expect(",")?;
                                }
                                v.push(#read?);
                            }
                            v
                        }
                        ::core::option::Option::None => p.types()?,
                    };
                }
            }
        })
    }

    /// 类型的去处：operand 的类型变量字段，或结果 / 类型变量字段本身
    fn type_target<'f>(&'f self, f: &'f Field) -> syn::Result<&'f Field> {
        match &f.role {
            Role::Operand { var: Some(var) } => self.s.by_ident(var).ok_or_else(|| (self.err)(format!("`${}`: 寄存器 operand 的类型不能放进类型列表", f.name))),
            Role::Operand { var: None } => Err((self.err)(format!("`${}` 的类型只能用 `type(${})` 单独读写", f.name, f.name))),
            Role::Result { .. } | Role::TypeVar => Ok(f),
            _ => Err((self.err)(format!("`type(${})`: 不是 operand 或类型", f.name))),
        }
    }

    /// `functional-type` 一边读到的类型分给几个分组
    fn assign_types(&self, ns: &[String], list: TokenStream) -> syn::Result<TokenStream> {
        if ns.is_empty() {
            return Ok(quote!());
        }
        if ns.len() > 1 {
            return self.assign_types_split(ns, list);
        }
        let target = self.type_target(self.field(&ns[0])?)?;
        let id = self.at(&target.ident);
        Ok(match target.arity {
            Arity::Variadic => quote!(#id = #list;),
            Arity::Optional => quote!(#id = #list.first().copied();),
            Arity::One => quote!(#id = #list.first().copied().unwrap_or_default();),
        })
    }

    /// 一边有多个分组（`functional-type($source $shape, $result)`）：按顺序分，单个分组各取一个，
    /// 至多一个变长分组拿走其余的；可选分组无法分辨，不支持
    fn assign_types_split(&self, ns: &[String], list: TokenStream) -> syn::Result<TokenStream> {

        let fields: Vec<&Field> = ns.iter().map(|n| self.field(n)).collect::<syn::Result<_>>()?;
        // 全是 operand：它们已先读到，各组的个数已知（MLIR 同），可选、变长分组都能分
        if fields.iter().all(|f| matches!(f.role, Role::Operand { .. })) {
            let mut out = quote! {
                let __list = &#list;
                let mut __at = 0usize;
            };
            for f in fields {
                let (oid, t) = (&f.ident, self.type_target(f)?);
                let id = self.at(&t.ident);
                let n = match f.arity {
                    Arity::One => quote!(1usize),
                    Arity::Optional => quote!(usize::from(__op.#oid.is_some())),
                    Arity::Variadic => quote!(__op.#oid.len()),
                };
                    let take = quote!(__list.iter().skip(__at).take(__n).copied());
                out.extend(match t.arity {
                    Arity::Variadic => quote! { let __n = #n; #id = #take.collect(); __at += __n; },
                    Arity::Optional => quote! { let __n = #n; #id = #take.next(); __at += __n; },
                    Arity::One => quote! { let __n = #n; if let ::core::option::Option::Some(t) = #take.next() { #id = t; } __at += __n; },
                });
            }
            out.extend(quote!(let _ = __at;));
            return Ok(quote!({ #out }));
        }
        let targets: Vec<&Field> = fields.iter().map(|f| self.type_target(f)).collect::<syn::Result<_>>()?;
        if targets.iter().any(|t| matches!(t.arity, Arity::Optional)) {
            return Err((self.err)("functional-type 一边有多个分组时不能有可选分组".into()));
        }
        if targets.iter().filter(|t| matches!(t.arity, Arity::Variadic)).count() > 1 {
            return Err((self.err)("functional-type 一边至多一个变长分组".into()));
        }
        let fixed = targets.iter().filter(|t| matches!(t.arity, Arity::One)).count();
        let mut out = quote! {
            let __list = &#list;
            let __rest = __list.len().saturating_sub(#fixed);
            let mut __at = 0usize;
        };
        for t in targets {
            let id = self.at(&t.ident);
            out.extend(match t.arity {
                Arity::Variadic => quote! {
                    #id = __list.iter().skip(__at).take(__rest).copied().collect();
                    __at += __rest;
                },
                _ => quote! {
                    #id = __list.get(__at).copied().unwrap_or_default();
                    __at += 1;
                },
            });
        }
        out.extend(quote!(let _ = __at;));
        Ok(quote!({ #out }))
    }

    /// 变量 `name` 在格式中（展平后）之后、跳过 attr-dict 与空白，是否紧跟 `:`
    fn followed_by_colon(&self, name: &str) -> bool {
        fn flat<'e>(elems: &'e [Elem], out: &mut Vec<&'e Elem>) {
            for e in elems {
                match e {
                    Elem::Group { elems, .. } => flat(elems, out),
                    Elem::Either { then, other, .. } => {
                        flat(then, out);
                        flat(other, out);
                    }
                    e => out.push(e),
                }
            }
        }
        let mut all = Vec::new();
        flat(&self.elems, &mut all);
        let mut after = all.into_iter().skip_while(|e| !matches!(e, Elem::Var(n) | Elem::QVar(n) if n == name)).skip(1);
        // 可以什么都不出现的：attr-dict、空白，以及可空的 operand（变长 / 可选，如 `$constraints $operands `:``
        // 在 operand 为空时，`:` 紧跟在属性后面，不能当成属性的类型后缀吞掉）
        let blank = |e: &Elem| {
            matches!(e, Elem::AttrDict(_))
                || matches!(e, Elem::Lit(l) if l.trim().is_empty())
                || matches!(e, Elem::Var(n) if self.field(n).is_ok_and(|f| matches!(f.role, Role::Operand { .. }) && !matches!(f.arity, Arity::One)))
        };
        if after.find(|e| !blank(e)).is_some_and(|e| matches!(e, Elem::Lit(l) if l == ":")) {
            return true;
        }
        // 中间隔着不含它的可选组（`$n (`,` $m^)? attr-dict `:`）：组可以不出现，同样按紧跟 `:` 处理
        fn tagged<'e>(elems: &'e [Elem], groups: &mut Vec<usize>, next: &mut usize, out: &mut Vec<(&'e Elem, Vec<usize>)>) {
            for e in elems {
                match e {
                    Elem::Group { elems, .. } => {
                        *next += 1;
                        groups.push(*next);
                        tagged(elems, groups, next, out);
                        groups.pop();
                    }
                    Elem::Either { then, other, .. } => {
                        *next += 1;
                        groups.push(*next);
                        tagged(then, groups, next, out);
                        tagged(other, groups, next, out);
                        groups.pop();
                    }
                    e => out.push((e, groups.clone())),
                }
            }
        }
        let mut all = Vec::new();
        tagged(&self.elems, &mut Vec::new(), &mut 0, &mut all);
        let Some(at) = all.iter().position(|(e, _)| matches!(e, Elem::Var(n) | Elem::QVar(n) if n == name)) else { return false };
        let mine = all[at].1.clone();
        all[at + 1..]
            .iter()
            .find(|(e, g)| !blank(e) && g.iter().all(|x| mine.contains(x)))
            .is_some_and(|(e, _)| matches!(e, Elem::Lit(l) if l == ":"))
    }

    /// 只写类型的可选组（`(`,` type($x)^)?`，`$x` 是前面已读过的可选 / 变长 operand）是否出现：看 `$x` 有没有值。
    /// 看后面的文字分不清：几个这样的组相邻时都以 `,` 开头。别的组为 `None`
    fn typed_group(&self, anchor: &str, elems: &[Elem]) -> Option<TokenStream> {
        /// `$name`（`true`）与 `type($name)`（`false`）在 `elems`（展平）里出现的次序
        fn seen(elems: &[Elem], name: &str, out: &mut Vec<bool>) {
            for e in elems {
                match e {
                    Elem::Var(n) | Elem::QVar(n) if n == name => out.push(true),
                    Elem::Operands(ns) if ns.iter().any(|n| n == name) => out.push(true),
                    Elem::TypeOf(n, _) if n == name => out.push(false),
                    Elem::Group { elems, .. } | Elem::OiList(elems) => seen(elems, name, out),
                    Elem::Either { then, other, .. } => {
                        seen(then, name, out);
                        seen(other, name, out);
                    }
                    _ => {}
                }
            }
        }
        let order = |elems: &[Elem]| {
            let mut v = Vec::new();
            seen(elems, anchor, &mut v);
            v
        };
        let f = self.field(anchor).ok().filter(|f| matches!(f.role, Role::Operand { .. }))?;
        if order(elems) != [false] || order(&self.elems).first() != Some(&true) {
            return None;
        }
        let id = &f.ident;
        match f.arity {
            Arity::One => None,
            Arity::Optional => Some(quote!(__op.#id.is_some())),
            Arity::Variadic => Some(quote!(!__op.#id.is_empty())),
        }
    }

    /// 可选组是否出现：看组内第一个实际元素（跳过空白字面量）
    fn ahead(&self, elems: &[Elem]) -> syn::Result<TokenStream> {
        let root = &self.s.root;
        let first = elems.iter().find(|e| !matches!(e, Elem::Lit(l) if l.trim().is_empty() || l == "\\n"));
        Ok(match first {
            Some(Elem::Lit(l)) => quote!(p.at_lit(#l)),
            Some(Elem::Var(n) | Elem::QVar(n)) => {
                let f = self.field(n)?;
                match &f.role {
                    Role::Operand { .. } => quote!({ p.ws(); p.peek() == ::core::option::Option::Some(b'%') }),
                    Role::Prop { .. } => {
                        let (ty, sp) = (&f.ty, spec(root, f));
                        quote!(<#ty as #root::PropValue>::ahead(p, &#sp))
                    }
                    Role::Region => quote!({ p.ws(); p.peek() == ::core::option::Option::Some(b'{') }),
                    Role::Successor => quote!({ p.ws(); p.peek() == ::core::option::Option::Some(b'^') }),
                    _ => return Err((self.err)(format!("可选组不能以 `${n}` 开头"))),
                }
            }
            _ => return Err((self.err)("可选组的第一个元素须为字面量或变量".into())),
        })
    }

    /// 读完后：operand（可能是先用后定义的占位）取它类型变量的类型
    fn typed(&self) -> TokenStream {
        let mut out = TokenStream::new();
        for f in &self.s.fields {
            let Role::Operand { var: Some(var) } = &f.role else { continue };
            let Some(v) = self.s.by_ident(var) else { continue };
            let (id, vid) = (&f.ident, self.at(&v.ident));
            out.extend(match (f.arity, v.arity) {
                (Arity::One, Arity::One) => quote!(p.typed(ssa, __op.#id, #vid);),
                (Arity::Optional, Arity::One) => quote! {
                    if let ::core::option::Option::Some(x) = __op.#id { p.typed(ssa, x, #vid); }
                },
                (Arity::Variadic, Arity::One) => quote! {
                    for x in __op.#id.clone() { p.typed(ssa, x, #vid); }
                },
                (_, Arity::Variadic) => quote! {
                    for (x, t) in __op.#id.iter().copied().zip(#vid.clone()) { p.typed(ssa, x, t); }
                },
                (Arity::One, Arity::Optional) => quote! {
                    if let ::core::option::Option::Some(t) = #vid.clone() { p.typed(ssa, __op.#id, t); }
                },
                (_, Arity::Optional) => quote!(),
            });
        }
        out
    }

    /// 一条推导规则对字段 `f` 的赋值
    fn apply(&self, f: &Field, rule: &Infer) -> TokenStream {
        let root = &self.s.root;
        let (id, me) = (&f.ident, self.at(&f.ident));
        // 推出的类型存进字段的一项
        let one = |e: TokenStream| {
            match f.arity {
                Arity::One => quote!(#me = #e;),
                Arity::Optional => quote!(if #me.is_some() { #me = ::core::option::Option::Some(#e); }),
                Arity::Variadic => {
                    // 变长的类型变量：按用它的 operand 个数补齐；变长的结果：逐个改写
                    let users = self.s.operands_of(id);
                    if users.is_empty() && matches!(f.role, Role::Result { .. }) {
                        // 变长结果、个数不由文本给出（如 `vector.to_elements`）：按写了几个结果名补齐
                        let fixed = self.s.fields.iter().filter(|r| r.ident != *id && matches!(r.role, Role::Result { .. })).count();
                        quote! {
                            if #me.is_empty() {
                                #me = ::std::vec![::core::default::Default::default(); p.result_count().saturating_sub(#fixed)];
                            }
                            for t in #me.iter_mut() { *t = #e; }
                        }
                    } else if users.is_empty() {
                        quote!(for t in #me.iter_mut() { *t = #e; })
                    } else {
                        let count = users.iter().map(|u| {
                            let uid = &u.ident;
                            match u.arity {
                                Arity::One => quote!(1usize),
                                _ => quote!(__op.#uid.iter().count()),
                            }
                        });
                        quote!(#me = ::std::vec![#e; 0 #(+ #count)*];)
                    }
                }
            }
        };
        let ctx = quote!(ssa.ctx());
        let variadic = |x: &syn::Ident| self.s.by_ident(x).is_some_and(|v| v.arity == Arity::Variadic);
        match rule {
            Infer::I1(x) => {
                let x = self.at(x);
                one(quote!(#root::Shaped::i1_like(#x, #ctx)))
            }
            // 变长对变长：整列照抄（如 `memref.distinct_objects` 的结果类型即操作数类型）
            Infer::Eq(x) if f.arity == Arity::Variadic && variadic(x) => {
                let x = self.at(x);
                quote!(#me = ::core::clone::Clone::clone(&#x);)
            }
            Infer::Eq(x) => one(self.at(x)),
            Infer::Of(x) => {
                let x = self.at(x);
                one(quote!(#ctx.attr_data(#x).own_type().unwrap_or_default()))
            }
            Infer::IsTy(t) => one(quote!(<#t as #root::TypeTrait>::ty(&<#t as ::core::default::Default>::default(), #ctx))),
            Infer::Is(t) => one(quote!(#root::Cursor::fixed_type(#ctx, #t))),
            Infer::El(x) => {
                let x = self.at(x);
                one(quote!(#root::Shaped::elem_of(#x, #ctx)))
            }
            Infer::Tensor(x) => {
                let x = self.at(x);
                quote!(#me = ::core::option::Option::Some(#x).filter(|t| #root::Shaped::tensor(*t, #ctx).is_some()).into_iter().collect();)
            }
            // 映射函数 `fn(&Context, Ty) -> Ty`；源是变长字段时收 `&[Ty]`
            Infer::Map(x, fun) => {
                let at = self.at(x);
                let x = if variadic(x) { quote!(&#at) } else { at };
                one(quote!(#fun(#ctx, #x)))
            }
        }
    }

    /// 读完后：按推导规则补结果类型，再补类型变量
    fn infer(&self) -> TokenStream {
        let mut out = TokenStream::new();
        for f in &self.s.fields {
            if let Role::Result { infer: Some(rule) } = &f.role {
                out.extend(self.apply(f, rule));
            }
        }
        for (var, rule) in &self.s.fixed {
            if let Some(v) = self.s.by_ident(var) {
                out.extend(self.apply(v, rule));
            }
        }
        out
    }

    // ---- 打印 ----

    fn print_elems(&self, elems: &[Elem], st: &mut Space) -> syn::Result<TokenStream> {
        let mut out = TokenStream::new();
        for e in elems {
            out.extend(self.print_elem(e, st)?);
        }
        Ok(out)
    }

    /// 变量 / 指令前的空格（MLIR：`shouldEmitSpace || !lastWasPunctuation` 时加）
    fn lead(st: &mut Space) -> TokenStream {
        let t = if st.space || !st.punct { quote!(out.push(' ');) } else { quote!() };
        st.punct = false;
        st.space = true;
        t
    }

    fn print_elem(&self, e: &Elem, st: &mut Space) -> syn::Result<TokenStream> {
        let root = &self.s.root;
        Ok(match e {
            Elem::Lit(l) if l.is_empty() => {
                st.space = false;
                st.punct = true;
                quote!()
            }
            // 空白字面量（`` ` ` ``）：原样打印，取消下一个元素前的空格
            Elem::Lit(l) if !l.is_empty() && l.trim().is_empty() => {
                st.space = false;
                quote!(out.push_str(#l);)
            }
            // 换行并缩进到本 op 的缩进（MLIR 的 `printNewline`）；之后的元素照常先补空格
            Elem::Lit(l) if l == "\\n" => {
                st.space = true;
                st.punct = false;
                quote!(out.push_str(&p.newline(0));)
            }
            Elem::Lit(l) => {
                let sp = if st.space && space_before(l, st.punct) { quote!(out.push(' ');) } else { quote!() };
                let c = l.chars().next().unwrap_or(' ');
                st.space = l.len() != 1 || !"<({[".contains(c);
                st.punct = c != '_' && !c.is_ascii_alphabetic();
                quote!(#sp out.push_str(#l);)
            }
            Elem::Var(n) | Elem::QVar(n) => {
                let f = self.field(n)?;
                // unit 属性（`bool`）与作锚点的结果不打印、也不加空格：它们只作为可选组的锚点
                if (matches!(f.role, Role::Prop { .. }) && is_bool(&f.ty)) || matches!(f.role, Role::Result { .. }) {
                    return Ok(quote!());
                }
                let lead = Self::lead(st);
                // `qualified($attr)`：属性写完整形式（`#nvvm.reduction<and>`），不省方言前缀
                if let (Elem::QVar(_), Role::Prop { .. }) = (e, &f.role) {
                    let (id, ty, sp) = (&f.ident, &f.ty, spec(root, f));
                    return Ok(quote! {
                        #lead
                        if let ::core::option::Option::Some(__a) = <#ty as #root::PropValue>::to_attr(&self.#id, ssa.ctx(), &#sp) {
                            out.push_str(&#root::Printer::attr_text(ssa.ctx(), __a));
                        }
                    });
                }
                let body = self.print_var(f)?;
                quote!(#lead #body)
            }
            Elem::Operands(ns) => {
                let lead = Self::lead(st);
                let pushes = ns.iter().map(|n| {
                    let f = self.field(n)?;
                    let id = &f.ident;
                    Ok(match f.arity {
                        Arity::One => quote!(__vs.push(self.#id);),
                        _ => quote!(__vs.extend(self.#id.iter().copied());),
                    })
                }).collect::<syn::Result<Vec<_>>>()?;
                quote! {
                    #lead
                    let mut __vs: ::std::vec::Vec<#root::ValueId> = ::std::vec::Vec::new();
                    #(#pushes)*
                    out.push_str(&p.values(&__vs));
                }
            }
            Elem::Regions(ns) => {
                let lead = Self::lead(st);
                let pushes = ns.iter().map(|n| {
                    let f = self.field(n)?;
                    let id = &f.ident;
                    Ok(match f.arity {
                        Arity::One => quote!(__rs.push(self.#id);),
                        _ => quote!(__rs.extend(self.#id.iter().copied());),
                    })
                }).collect::<syn::Result<Vec<_>>>()?;
                let show = self.show_region(quote!(*r));
                quote! {
                    #lead
                    let mut __rs: ::std::vec::Vec<#root::RegionId> = ::std::vec::Vec::new();
                    #(#pushes)*
                    for (k, r) in __rs.iter().enumerate() {
                        if k > 0 { out.push_str(", "); }
                        out.push_str(&#show);
                    }
                }
            }
            Elem::TypeOf(n, _) => {
                let lead = Self::lead(st);
                let f = self.field(n)?;
                let ts = self.types_of(f)?;
                match &f.stripped {
                    Some(of) => quote! {
                        #lead
                        out.push_str(&#ts.iter().map(|&t| #root::Printer::type_stripped::<#of>(ssa.ctx(), t)).collect::<::std::vec::Vec<_>>().join(", "));
                    },
                    None => quote! {
                        #lead
                        out.push_str(&#root::Printer::types_text(ssa.ctx(), #ts));
                    },
                }
            }
            Elem::TypeList(ns) => {
                let lead = Self::lead(st);
                let mut parts = Vec::new();
                for n in ns {
                    parts.push(self.types_of(self.field(n)?)?);
                }
                quote! {
                    #lead
                    let mut __ts = ::std::vec::Vec::new();
                    #(__ts.extend(#parts);)*
                    out.push_str(&#root::Printer::types_text(ssa.ctx(), __ts));
                }
            }
            Elem::FnType(ins, outs) => {
                let lead = Self::lead(st);
                let a: Vec<TokenStream> = ins.iter().map(|n| self.types_of(self.field(n)?)).collect::<syn::Result<_>>()?;
                let b: Vec<TokenStream> = outs.iter().map(|n| self.types_of(self.field(n)?)).collect::<syn::Result<_>>()?;
                quote! {
                    #lead
                    let mut __ins = ::std::vec::Vec::new();
                    #(__ins.extend(#a);)*
                    let mut __outs = ::std::vec::Vec::new();
                    #(__outs.extend(#b);)*
                    out.push_str(&#root::Printer::signature_text(ssa.ctx(), &__ins, &__outs));
                }
            }
            Elem::AttrDict(kw) => {
                st.punct = false;
                // 有 prop-dict 时属性字段写在那里，attr-dict 只写其余的
                let extra = if self.elems.contains(&Elem::PropDict) { Vec::new() } else { self.extra_props() };
                // 分组大小永远不在 attr-dict 里打印（MLIR 同）
                let call = if *kw { quote!(p.attributes(ssa.ctx(), &__all, &["operandSegmentSizes", "resultSegmentSizes"])) } else { quote!(p.attr_dict(ssa.ctx(), &__all, &["operandSegmentSizes", "resultSegmentSizes"])) };
                quote! {
                    let mut __all = self.attrs.clone();
                    #(#extra)*
                    #root::Printer::sort_by_name(ssa.ctx(), &mut __all);
                    out.push_str(&#call);
                }
            }
            Elem::Group { anchor, elems } => {
                let cond = self.present(self.field(anchor)?)?;
                let body = self.print_elems(elems, st)?;
                quote! {
                    if #cond {
                        #body
                    }
                }
            }
            Elem::Either { anchor, then, other } => {
                let cond = self.present(self.field(anchor)?)?;
                let mut st2 = *st;
                let a = self.print_elems(then, st)?;
                let b = self.print_elems(other, &mut st2)?;
                quote! {
                    if #cond { #a } else { #b }
                }
            }
            Elem::IndexList(d, s_, paren) => {
                let lead = Self::lead(st);
                let optional = super::wrapped(&self.field(s_)?.ty, "Option").is_some();
                let (d, s_) = (&self.field(d)?.ident, &self.field(s_)?.ident);
                let (open, shut) = if *paren { ("(", ")") } else { ("[", "]") };
                if optional {
                    quote! {
                        if let ::core::option::Option::Some(__s) = self.#s_ {
                            #lead
                            out.push_str(&p.index_list(ssa.ctx(), &self.#d, __s, #open, #shut));
                        }
                    }
                } else {
                    quote! {
                        #lead
                        out.push_str(&p.index_list(ssa.ctx(), &self.#d, self.#s_, #open, #shut));
                    }
                }
            }
            Elem::Fill(n, _) => return Err((self.err)(format!("`{n}(..)` 只用于类型、属性"))),
            Elem::Struct(_) => return Err((self.err)("`struct(..)` 只用于类型、属性".into())),
            Elem::Async(tok, deps) => {
                let lead = Self::lead(st);
                let has = self.present(self.field(tok)?)?;
                let d = &self.field(deps)?.ident;
                quote! {
                    #lead
                    let __tok = #has;
                    if __tok {
                        out.push_str("async");
                    }
                    if !self.#d.is_empty() {
                        if __tok {
                            out.push(' ');
                        }
                        out.push('[');
                        out.push_str(&p.values(&self.#d));
                        out.push(']');
                    }
                }
            }
            // `<{..}>`：没写进格式、且不是缺省值的属性字段；一个都没有时整个省掉
            Elem::PropDict => {
                st.punct = false;
                let extra = self.extra_props();
                quote! {
                    let mut __all: ::std::vec::Vec<(#root::Sym, #root::Attr)> = ::std::vec::Vec::new();
                    #(#extra)*
                    #root::Printer::sort_by_name(ssa.ctx(), &mut __all);
                    // MLIR 总是先写一个空格，再在非空时写 `<{..}>`（空时留下两个空格）
                    out.push(' ');
                    let __d = p.attr_dict(ssa.ctx(), &__all, &[]);
                    if let ::core::option::Option::Some(rest) = __d.strip_prefix(' ') {
                        out.push('<');
                        out.push_str(rest);
                        out.push('>');
                    }
                }
            }
            Elem::Custom { name, .. } => return Err((self.err)(format!("`custom<{name}>` 尚未支持"))),
            Elem::OiList(clauses) => {
                let mut out = TokenStream::new();
                for c in clauses {
                    let Elem::Group { anchor, elems } = c else { continue };
                    let cond = self.present(self.field(anchor)?)?;
                    let body = self.print_elems(elems, st)?;
                    out.extend(quote!(if #cond { #body }));
                }
                out
            }
        })
    }

    fn print_var(&self, f: &Field) -> syn::Result<TokenStream> {
        let root = &self.s.root;
        let id = &f.ident;
        Ok(match (&f.role, f.arity) {
            (Role::Operand { .. }, Arity::One) => quote!(out.push_str(&p.value(self.#id));),
            (Role::Operand { .. }, Arity::Optional) => quote! {
                if let ::core::option::Option::Some(v) = self.#id { out.push_str(&p.value(v)); }
            },
            (Role::Operand { .. }, Arity::Variadic) => quote!(out.push_str(&p.values(&self.#id));),
            (Role::Prop { .. }, _) => {
                let (ty, sp) = (&f.ty, spec(root, f));
                quote!(out.push_str(&<#ty as #root::PropValue>::print(&self.#id, ssa.ctx(), &#sp));)
            }
            (Role::Region, Arity::One) => {
                let show = self.show_region(quote!(self.#id));
                quote!(out.push_str(&#show);)
            }
            (Role::Region, _) => {
                let show = self.show_region(quote!(*r));
                quote! {
                    for (k, r) in self.#id.iter().enumerate() {
                        if k > 0 { out.push_str(", "); }
                        out.push_str(&#show);
                    }
                }
            }
            (Role::Successor, Arity::One) => quote!(out.push_str(&p.label(self.#id));),
            (Role::Successor, _) => quote! {
                for (k, b) in self.#id.iter().enumerate() {
                    if k > 0 { out.push_str(", "); }
                    out.push_str(&p.label(*b));
                }
            },
            _ => return Err((self.err)(format!("`${}` 不能直接打印", f.name))),
        })
    }

    /// `type($x)` 打印的类型列表（`Vec<Ty>` 表达式）：operand 取自 StaticSingleAssignment，结果 / 类型变量取自字段
    fn types_of(&self, f: &Field) -> syn::Result<TokenStream> {
        let root = &self.s.root;
        let id = &f.ident;
        Ok(match (&f.role, f.arity) {
            (Role::Operand { .. }, Arity::One) => quote!(::std::vec![ssa.value(self.#id).ty()]),
            (Role::Operand { .. }, _) => quote!(self.#id.iter().map(|v| ssa.value(*v).ty()).collect::<::std::vec::Vec<_>>()),
            (Role::Result { .. }, Arity::One) if f.reg => quote!(::std::vec![#root::Reg::ty(self.#id, ssa.ctx())]),
            (Role::Result { .. }, _) if f.reg => quote!(self.#id.iter().map(|&r| #root::Reg::ty(r, ssa.ctx())).collect::<::std::vec::Vec<_>>()),
            (Role::Result { .. }, Arity::One) => quote!(::std::vec![self.#id]),
            (Role::Result { .. }, _) => quote!(self.#id.iter().copied().collect::<::std::vec::Vec<_>>()),
            // 只在 custom 形式里出现的类型变量：取用它的第一个 operand 的类型
            (Role::TypeVar, _) => {
                let users = self.s.operands_of(id);
                let Some(u) = users.first() else { return Err((self.err)(format!("类型变量 `{}` 没有 operand 使用", f.name))) };
                self.types_of(u)?
            }
            _ => return Err((self.err)(format!("`type(${})`: 不是 operand 或类型", f.name))),
        })
    }

    /// 可选组锚点是否出现
    fn present(&self, f: &Field) -> syn::Result<TokenStream> {
        let root = &self.s.root;
        let id = &f.ident;
        Ok(match (&f.role, f.arity) {
            (Role::Prop { .. }, _) => {
                let (ty, sp) = (&f.ty, spec(root, f));
                quote!(<#ty as #root::PropValue>::present(&self.#id, ssa.ctx(), &#sp))
            }
            (_, Arity::Optional) => quote!(self.#id.is_some()),
            (_, Arity::Variadic) => quote!(!self.#id.is_empty()),
            (Role::Region, Arity::One) => quote!(!ssa.region(self.#id).blocks().is_empty()),
            (_, Arity::One) => quote!(true),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lit(s: &str) -> Elem {
        Elem::Lit(s.into())
    }

    fn var(s: &str) -> Elem {
        Elem::Var(s.into())
    }

    #[test]
    fn fill_directives() {
        let fill = |n: &str, a: &[(&str, bool)]| Elem::Fill(n.into(), a.iter().map(|x| (x.0.into(), x.1)).collect());
        assert_eq!(parse("shape($s, $e)").unwrap(), vec![fill("shape", &[("s", false), ("e", false)])]);
        assert_eq!(parse("sized_int($lo, ref($ty))").unwrap(), vec![fill("sized_int", &[("lo", false), ("ty", true)])]);
        // `ref` 的不算填了
        assert_eq!(names(&parse("sized_int($lo, ref($ty))").unwrap()), ["lo"]);
        assert_eq!(parse("struct($a, b = shape($s, $e))").unwrap(), vec![Elem::Struct(vec![("a".into(), var("a")), ("b".into(), fill("shape", &[("s", false), ("e", false)]))])]);
        assert_eq!(parse("(`<` struct(params)^ `>`)?").unwrap(), vec![Elem::Group { anchor: "params".into(), elems: vec![Elem::Lit("<".into()), Elem::Struct(vec![]), Elem::Lit(">".into())] }]);
        // 反例：没有锚点的组、`struct` 里不是字段的项、不闭合
        for bad in ["(`<` struct(params) `>`)?", "struct(a)", "struct(a = $b)", "struct($a"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        // 反例：没列出的指令、缺括号、参数不是字段、op 里用
        for bad in ["shapes($s, $e)", "shape($s, $e", "shape(s, e)", "shape($s + $e)", "shape"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn addi() {
        let f = parse("$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($result)").unwrap();
        assert_eq!(f.len(), 7);
        assert_eq!(f[0], var("lhs"));
        assert_eq!(f[1], lit(","));
        assert_eq!(f[3], Elem::Group { anchor: "overflowFlags".into(), elems: vec![lit("overflow"), lit(""), var("overflowFlags")] });
        assert_eq!(f[4], Elem::AttrDict(false));
        assert_eq!(f[6], Elem::TypeOf("result".into(), false));
    }

    #[test]
    fn directives() {
        let f = parse("custom<Foo>($a, type($b), \"{}\") functional-type($x, $y) qualified(type($t)) oilist(`a` $a | `b` $b)").unwrap();
        assert!(matches!(&f[0], Elem::Custom { name, args } if name == "Foo" && args.len() == 3));
        assert_eq!(f[1], Elem::FnType(vec!["x".into()], vec!["y".into()]));
        assert_eq!(f[2], Elem::TypeOf("t".into(), true));
        assert!(matches!(&f[3], Elem::OiList(cs) if cs.len() == 2));
        assert!(parse("$a (`x` $b)").is_err());
    }

    #[test]
    fn empty_and_whitespace() {
        assert_eq!(parse("").unwrap(), vec![]);
        assert_eq!(parse("   ").unwrap(), vec![]);
        // 空字面量只控制空格，`\n` 换行，`` ` ` `` 是空格字面量
        assert_eq!(parse("`` `\\n` ` `").unwrap(), vec![lit(""), lit("\\n"), lit(" ")]);
    }

    #[test]
    fn literals_keep_punctuation() {
        let f = parse("`(` `->` `[` `]` `)` `<` `>` `{` `}` `=` `:` `,`").unwrap();
        let want: Vec<Elem> = ["(", "->", "[", "]", ")", "<", ">", "{", "}", "=", ":", ","].iter().map(|s| lit(s)).collect();
        assert_eq!(f, want);
        assert_eq!(parse("`to` `step`").unwrap(), vec![lit("to"), lit("step")]);
    }

    #[test]
    fn variables() {
        assert_eq!(parse("$a $b_c $operandSegmentSizes $x1").unwrap(), vec![var("a"), var("b_c"), var("operandSegmentSizes"), var("x1")]);
        // 变量后紧跟的字面量
        assert_eq!(parse("$a`,`$b").unwrap(), vec![var("a"), lit(","), var("b")]);
        // 组外的锚点 `^` 被吃掉
        assert_eq!(parse("$a^").unwrap(), vec![var("a")]);
    }

    #[test]
    fn type_directives() {
        assert_eq!(parse("type($a)").unwrap(), vec![Elem::TypeOf("a".into(), false)]);
        assert_eq!(parse("type($a, $b)").unwrap(), vec![Elem::TypeList(vec!["a".into(), "b".into()])]);
        assert_eq!(parse("type( $a ,$b , $c )").unwrap(), vec![Elem::TypeList(vec!["a".into(), "b".into(), "c".into()])]);
        assert_eq!(parse("qualified(type($a))").unwrap(), vec![Elem::TypeOf("a".into(), true)]);
        assert_eq!(parse("qualified($a)").unwrap(), vec![Elem::QVar("a".into())]);
        assert_eq!(parse("functional-type($a, $b)").unwrap(), vec![Elem::FnType(vec!["a".into()], vec!["b".into()])]);
        // 一边可以是空的
        assert_eq!(parse("functional-type(, $b)").unwrap(), vec![Elem::FnType(vec![], vec!["b".into()])]);
        assert_eq!(parse("functional-type(operands, results)").unwrap(), vec![Elem::FnType(vec!["operands".into()], vec!["results".into()])]);
        assert_eq!(parse("operands attr-dict").unwrap(), vec![Elem::Operands(vec![]), Elem::AttrDict(false)]);
        assert_eq!(parse("attr-dict-with-keyword regions").unwrap(), vec![Elem::AttrDict(true), Elem::Regions(vec![])]);
        assert_eq!(parse("`->` type(results)").unwrap(), vec![Elem::Lit("->".into()), Elem::TypeList(vec!["results".into()])]);
        assert_eq!(parse("qualified(type(operands))").unwrap(), vec![Elem::TypeList(vec!["operands".into()])]);
    }

    #[test]
    fn dicts() {
        assert_eq!(parse("attr-dict").unwrap(), vec![Elem::AttrDict(false)]);
        assert_eq!(parse("attr-dict-with-keyword").unwrap(), vec![Elem::AttrDict(true)]);
        assert_eq!(parse("prop-dict attr-dict").unwrap(), vec![Elem::PropDict, Elem::AttrDict(false)]);
    }

    #[test]
    fn builtins() {
        assert_eq!(parse("index_list($dynamic, $static)").unwrap(), vec![Elem::IndexList("dynamic".into(), "static".into(), false)]);
        assert_eq!(parse("index_list( $d ,$s )").unwrap(), vec![Elem::IndexList("d".into(), "s".into(), false)]);
        assert_eq!(parse("index_list($d, $s, paren)").unwrap(), vec![Elem::IndexList("d".into(), "s".into(), true)]);
        assert_eq!(parse("async($asyncToken, $asyncDependencies)").unwrap(), vec![Elem::Async("asyncToken".into(), "asyncDependencies".into())]);
        assert!(parse("index_list($d)").is_err());
        assert!(parse("async($t, $d").is_err());
    }

    #[test]
    fn ref_unwraps() {
        assert_eq!(parse("ref($a)").unwrap(), vec![var("a")]);
        assert_eq!(parse("ref(type($a))").unwrap(), vec![Elem::TypeOf("a".into(), false)]);
        assert!(parse("ref($a $b)").is_err());
    }

    #[test]
    fn group_anchors() {
        // 锚点在 type(..) 上
        let f = parse("(`:` type($a)^)?").unwrap();
        assert_eq!(f, vec![Elem::Group { anchor: "a".into(), elems: vec![lit(":"), Elem::TypeOf("a".into(), false)] }]);
        // 锚点不必是第一个变量
        let f = parse("(`(` $ops^ `:` type($ops) `)`)?").unwrap();
        assert!(matches!(&f[0], Elem::Group { anchor, elems } if anchor == "ops" && elems.len() == 5));
        let f = parse("(`x` $a `y` $b^)?").unwrap();
        assert!(matches!(&f[0], Elem::Group { anchor, .. } if anchor == "b"));
        // 字面量里的 `^` 不是锚点
        assert!(parse("(`^` $a)?").is_err());
    }

    #[test]
    fn nested_groups() {
        let f = parse("(`ins` `(` $inputs^ (`:` type($inputs)^)? `)`)? $tail").unwrap();
        assert_eq!(f.len(), 2);
        let Elem::Group { anchor, elems } = &f[0] else { panic!("{f:?}") };
        assert_eq!(anchor, "inputs");
        assert_eq!(elems.len(), 5);
        assert!(matches!(&elems[3], Elem::Group { anchor, .. } if anchor == "inputs"));
        assert_eq!(f[1], var("tail"));
    }

    #[test]
    fn alternatives() {
        let f = parse("($a^ `x`):(`none`)? attr-dict").unwrap();
        assert_eq!(f[0], Elem::Either { anchor: "a".into(), then: vec![var("a"), lit("x")], other: vec![lit("none")] });
        assert_eq!(f[1], Elem::AttrDict(false));
        // 空格：`) : (`
        let f = parse("($a^) : (`n`)?").unwrap();
        assert!(matches!(&f[0], Elem::Either { .. }));
        assert!(parse("($a^):(`n`)").is_err());
    }

    #[test]
    fn oilist_clauses() {
        let f = parse("oilist(`lb` $lb | `ub` $ub `:` type($ub) | `step` $step) attr-dict").unwrap();
        let Elem::OiList(cs) = &f[0] else { panic!("{f:?}") };
        let anchors: Vec<&str> = cs.iter().map(|c| match c {
            Elem::Group { anchor, .. } => anchor.as_str(),
            e => panic!("{e:?}"),
        }).collect();
        assert_eq!(anchors, ["lb", "ub", "step"]);
        assert_eq!(f[1], Elem::AttrDict(false));
        assert!(parse("oilist (`a` $a)").is_ok());
        assert!(parse("oilist(`a` | `b` $b)").is_err(), "每个子句都要有变量");
        assert!(parse("oilist(`a` $a").is_err());
    }

    #[test]
    fn custom_args() {
        let f = parse("custom<Dims>($a, ref($b), type($c), \"x, y\", `kw`)^ attr-dict").unwrap();
        let Elem::Custom { name, args } = &f[0] else { panic!("{f:?}") };
        assert_eq!(name, "Dims");
        // 引号里的逗号不切开，原样传
        assert_eq!(args, &vec![var("a"), var("b"), Elem::TypeOf("c".into(), false), lit("x, y"), lit("kw")]);
        assert_eq!(f[1], Elem::AttrDict(false));
        // 嵌套括号、尖括号里的逗号不切开
        let f = parse("custom<F>(type($a, $b), qualified(type($c)))").unwrap();
        assert!(matches!(&f[0], Elem::Custom { args, .. } if args.len() == 2));
        assert!(parse("custom<F>").is_err());
        assert!(parse("custom<F>($a").is_err());
        assert!(parse("custom<F($a)").is_err());
        assert!(parse("custom<F>($a $b)").is_err());
    }

    #[test]
    fn errors() {
        for bad in ["$", "`abc", "(`x` $a^)", "(`x` $a^", "type($a", "type(a)", "foo", "$a )", "$a |", "qualified($a $b)"] {
            assert!(parse(bad).is_err(), "`{bad}` 应当报错");
        }
    }

    #[test]
    fn names_in_order() {
        let f = parse("$a (`x` $b^ ($c^)?)? custom<F>($d) oilist(`e` $e) ($f^):($g)? index_list($h, $i) async($j, $k) type($z) attr-dict").unwrap();
        // type(..) 只是类型，不算出现变量
        assert_eq!(names(&f), ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"]);
    }

    #[test]
    fn helpers() {
        assert_eq!(close_paren("a, (b), `)` c) d"), Some(13));
        assert_eq!(close_paren("(a"), None);
        assert_eq!(pieces("$a, type($b, $c), \"x,y\", `,`"), vec!["$a", " type($b, $c)", " \"x,y\"", " `,`"]);
        assert_eq!(pieces(""), Vec::<&str>::new());
        assert_eq!(anchor("`x` $a^ `)`"), Some("a".into()));
        assert_eq!(anchor("`x` type($t)^)"), Some("t".into()));
        assert_eq!(anchor("($a^) $b"), None, "内层组的锚点不算");
        assert_eq!(anchor("`x` $a) $b^"), None, "组结束后的不算");
    }

    #[test]
    fn spacing_rules() {
        // 多字符字面量与 `->` 前总有空格
        assert!(space_before("to", true));
        assert!(space_before("->", false));
        // 标点之后：`)`、`>`、`]`、`}`、`,` 前不空格
        for c in [")", ">", "]", "}", ","] {
            assert!(!space_before(c, true), "{c}");
        }
        assert!(space_before("(", true));
        // 非标点之后：括号类与逗号前都不空格
        for c in ["<", ">", "(", ")", "{", "}", "[", "]", ","] {
            assert!(!space_before(c, false), "{c}");
        }
        assert!(space_before(":", false));
        assert!(space_before("=", true));
    }
}
