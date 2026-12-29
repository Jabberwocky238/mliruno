//! llvm 方言几个 op 共用的读写片段（自旧 mliruno `_syntax.rs` 搬入）。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Context, StaticSingleAssignment, Sym, Ty, ValueId};

use super::{CConv, TailCallKind, UnnamedAddr, Visibility};
use crate::{Cases, Cursor, Linkage, ParseError, Printer};
use crate::traits::LlvmTy;
use crate::Const;

/// `llvm.mlir.global` / `llvm.mlir.alias` 符号前面的部分（MLIR 的 `parseCommonGlobalAndAlias`）
pub(super) struct Common {
    pub(super) linkage: Linkage,
    pub(super) visibility: Visibility,
    pub(super) thread_local: bool,
    pub(super) unnamed_addr: UnnamedAddr,
    /// 只有允许时（`constant` 参数）才读
    pub(super) constant: bool,
}

/// 字符串属性写成 `"..."`；不是字符串的照属性写
pub(super) fn str_text(ctx: &Context, a: Attr) -> String {
    Const::str_of(ctx, a).map_or_else(|| Printer::attr_text(ctx, a), Printer::quoted)
}

/// 读 `linkage? visibility? thread_local? unnamed_addr? constant?`（顺序同 MLIR：链接属性只能在最前）
pub(super) fn parse_common(p: &mut Cursor<'_, '_>, constant: bool) -> Result<Common, ParseError> {
    let mut c = Common { linkage: Linkage::External, visibility: Visibility::Default, thread_local: false, unnamed_addr: UnnamedAddr::None, constant: false };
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
        if first && let Some(l) = Linkage::from_word(word) {
            c.linkage = l;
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

/// 写 [`parse_common`] 读的部分（不含 `constant`），每项后带一个空格
pub(super) fn print_common(linkage: Linkage, visibility: Visibility, thread_local: bool, unnamed_addr: UnnamedAddr) -> String {
    let mut out = String::from(linkage.word());
    out.push(' ');
    for (on, word) in [(visibility != Visibility::Default, visibility.word()), (thread_local, "thread_local"), (unnamed_addr != UnnamedAddr::None, unnamed_addr.word())] {
        if on {
            out.push_str(word);
            out.push(' ');
        }
    }
    out
}

/// 字符串内容 `text` 的字节数：不合法 UTF-8 的字节 b 存成字符 `U+10FF00 + b`，算一个
pub(super) fn str_len(text: &str) -> usize {
    text.chars().map(|c| if LlvmTy::is_raw_byte(c) { 1 } else { c.len_utf8() }).sum()
}

/// 从属性列表里取出名为 `name` 的一项（其余留在原处）；没有值的写法取出后为 `None`
pub(super) fn take(ctx: &Context, attrs: &mut Vec<(Sym, Attr)>, name: &str) -> Option<Attr> {
    let i = attrs.iter().position(|&(n, _)| ctx.sym_str(n) == name)?;
    Some(attrs.remove(i).1).filter(|&a| a != Attr::UNIT)
}

/// 把 `(名字, 值)` 并进属性列表并按名字排序（打印 attr-dict 前把放在 property 里的项放回去）
pub(super) fn with_props(ctx: &Context, attrs: &[(Sym, Attr)], props: &[(&str, Option<Attr>)]) -> Vec<(Sym, Attr)> {
    let mut all = attrs.to_vec();
    all.extend(props.iter().filter_map(|&(n, v)| Some((ctx.sym(n), v?))));
    all.sort_by(|a, b| ctx.sym_str(a.0).cmp(ctx.sym_str(b.0)));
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
    Ok((pred, lhs, rhs, attrs, crate::Shaped::i1_like(ty, ssa.ctx())))
}

/// 比较 op 的 ` "pred" %lhs, %rhs attr-dict : type`（`attrs` 已含要写出的 property）
pub(super) fn print_cmp(ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>, pred: &str, lhs: ValueId, rhs: ValueId, attrs: &[(Sym, Attr)]) -> String {
    let ctx = ssa.ctx();
    alloc::format!(" \"{pred}\" {}, {}{} : {}", p.value(lhs), p.value(rhs), p.attr_dict(ctx, attrs, &[]), Printer::type_text(ctx, ssa.value(lhs).ty()))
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
pub(super) fn position_attr(ctx: &Context, pos: &[i64], width: u32) -> Attr {
    ctx.attr(AttrData::DenseArray { elem: ctx.int(width), values: pos.into() })
}

/// 位置属性里的下标
pub(super) fn position_of(ctx: &Context, a: Attr) -> &[i64] {
    match ctx.attr_data(a) {
        AttrData::DenseArray { values, .. } => values,
        _ => &[],
    }
}

/// 打印位置 `[i, j, ..]`
pub(super) fn print_position(ctx: &Context, a: Attr) -> String {
    let pos: Vec<String> = position_of(ctx, a).iter().map(|i| alloc::format!("{i}")).collect();
    alloc::format!("[{}]", pos.join(", "))
}

/// 调用前的 `cconv? tailcallkind?`（`tail` 为假时只读调用约定，如 `llvm.invoke`）
pub(super) fn parse_call_keywords(p: &mut Cursor<'_, '_>, tail: bool) -> Result<(Option<CConv>, Option<TailCallKind>), ParseError> {
    let (mut cconv, mut kind) = (None, None);
    p.ws();
    if p.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
        let w = p.ident()?;
        kind = TailCallKind::from_word(w).filter(|_| tail);
        if kind.is_none() {
            cconv = CConv::from_word(w);
            if cconv.is_none() {
                return p.err(alloc::format!("unknown calling convention '{w}'"));
            }
            p.ws();
            if tail && p.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
                let w = p.ident()?;
                kind = TailCallKind::from_word(w);
                if kind.is_none() {
                    return p.err(alloc::format!("unknown tail call kind '{w}'"));
                }
            }
        }
    }
    Ok((cconv, kind))
}

/// 调用前的 `cconv tailcallkind `（取缺省值的不写）
pub(super) fn print_call_keywords(cconv: Option<CConv>, kind: Option<TailCallKind>) -> String {
    let mut out = String::new();
    for w in [cconv.filter(|c| *c != CConv::ccc).map(CConv::word), kind.filter(|k| *k != TailCallKind::none).map(TailCallKind::word)].into_iter().flatten() {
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
    match p.ctx().attr_data(a) {
        AttrData::SymbolRef(_) => Ok((None, Some(a))),
        _ => p.err("expected a symbol reference or a function pointer"),
    }
}

/// 可选的 `vararg(type)`
pub(super) fn parse_vararg(ctx: &Context, p: &mut Cursor<'_, '_>) -> Result<Option<Attr>, ParseError> {
    if !p.eat_kw("vararg") {
        return Ok(None);
    }
    p.expect("(")?;
    let t = p.ty()?;
    p.expect(")")?;
    Ok(Some(ctx.attr(AttrData::Type(t))))
}

/// ` vararg(type)`（没有为空串）
pub(super) fn print_vararg(ctx: &Context, v: Option<Attr>) -> String {
    v.map_or_else(String::new, |a| alloc::format!(" vararg({})", Printer::attr_text(ctx, a)))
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
            tags.push(Const::str_attr(p.ctx(), &tag));
            if !p.eat(",") {
                break;
            }
        }
        p.expect("]")?;
    }
    let ctx = p.ctx();
    let tags = (!tags.is_empty()).then(|| ctx.attr(AttrData::Array(tags.into())));
    Ok(Bundles { operands, sizes: position_attr(ctx, &sizes, 32), tags })
}

/// ` ["tag"(%a : t), ..]`（没有 bundle 为空串）
pub(super) fn print_bundles(p: &Printer<'_>, ssa: &StaticSingleAssignment<'_>, operands: &[ValueId], sizes: Attr, tags: Option<Attr>) -> String {
    let ctx = ssa.ctx();
    let sizes = position_of(ctx, sizes);
    if sizes.is_empty() {
        return String::new();
    }
    let tags = tags.and_then(|a| Const::array_of(ctx, a)).unwrap_or(&[]);
    let mut at = 0;
    let parts: Vec<String> = sizes
        .iter()
        .enumerate()
        .map(|(i, &n)| {
            let vs = &operands[at..at + n as usize];
            at += n as usize;
            let tag = tags.get(i).map_or_else(|| String::from("\"\""), |&a| str_text(ctx, a));
            if vs.is_empty() {
                return alloc::format!("{tag}()");
            }
            alloc::format!("{tag}({} : {})", p.values(vs), Printer::types_text(ctx, vs.iter().map(|v| ssa.value(*v).ty())))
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
    let ctx = p.ctx();
    Ok((results, crate::ir::Args::per_value(ctx, a.attrs), crate::ir::Args::per_value(ctx, res_attrs)))
}

/// ` : (fnptr-type, )?(args {attrs}) -> results`（没有结果写 `-> ()`）
pub(super) fn print_call_sig(ssa: &StaticSingleAssignment<'_>, fnptr: Option<ValueId>, args: &[ValueId], results: &[Ty], arg_attrs: Option<Attr>, res_attrs: Option<Attr>) -> String {
    let ctx = ssa.ctx();
    let ty = |v: ValueId| Printer::type_text(ctx, ssa.value(v).ty());
    let mut out = String::from(" : ");
    if let Some(f) = fnptr {
        out.push_str(&alloc::format!("{}, ", ty(f)));
    }
    let ins: Vec<String> = args.iter().enumerate().map(|(i, &v)| alloc::format!("{}{}", ty(v), crate::ir::Args::dict_text(ctx, crate::ir::Args::dict_at(ctx, &arg_attrs, i)))).collect();
    out.push_str(&alloc::format!("({})", ins.join(", ")));
    let rs = crate::ir::Args::print_results(ctx, results, &res_attrs);
    out.push_str(if rs.is_empty() { " -> ()" } else { &rs });
    out
}

/// `llvm.func` 符号前的 `linkage? visibility? unnamed_addr? cconv?`
pub(super) struct FuncKeywords {
    pub(super) linkage: Linkage,
    pub(super) visibility: Visibility,
    pub(super) unnamed_addr: UnnamedAddr,
    pub(super) cconv: CConv,
}

/// 读 [`FuncKeywords`]（MLIR `LLVMFuncOp::parse` 的顺序：链接、可见性、unnamed_addr、调用约定，各自可省）
pub(super) fn parse_func_keywords(p: &mut Cursor<'_, '_>) -> Result<FuncKeywords, ParseError> {
    let mut k = FuncKeywords { linkage: Linkage::External, visibility: Visibility::Default, unnamed_addr: UnnamedAddr::None, cconv: CConv::ccc };
    let mut stage = 0;
    loop {
        p.ws();
        if p.peek() == Some(b'@') {
            break;
        }
        let word = p.ident()?;
        if stage < 1 && let Some(l) = Linkage::from_word(word) {
            k.linkage = l;
            stage = 1;
        } else if stage < 2 && let Some(v) = Visibility::from_word(word) {
            k.visibility = v;
            stage = 2;
        } else if stage < 3 && let Some(u) = UnnamedAddr::from_word(word) {
            k.unnamed_addr = u;
            stage = 3;
        } else if stage < 4 && let Some(c) = CConv::from_word(word) {
            k.cconv = c;
            stage = 4;
        } else {
            return p.err(alloc::format!("unexpected `{word}`"));
        }
    }
    Ok(k)
}
