//! affine 各 op 共用的 custom 形式片段：
//! - 用 SSA 名写的仿射表达式（MLIR 的 `parseAffineMapOfSSAIds` / `printAffineMapOfSSAIds`）：`%m[%i + 1, symbol(%n)]`；
//! - map 加维度、符号操作数的调用形式 `#map(%a)[%b]`；
//! - `affine.for` 的上下界（`0`、`%n`、`[max ]#map(..)[..]`）。
//!
//! 读 SSA 形式时把每个值换成 `d<i>` / `s<j>`、拼成仿射映射的文字再交给 [`AffineMap::parse`]，
//! 化简规则与读 `affine_map<..>` 时完全相同。

use mlircontext::{Attr, AttrData, AttrTrait, Interners, StaticSingleAssignment, Ty, ValueId};

use crate::{AffineExpr, AffineMap, Cursor, ParseError, Printer};

/// 读 SSA 形式的表达式时的编号：维度、符号各自按首次出现编号；`local` 是当前作用域里出现过的值
/// 与它写成的文字（同一作用域里 `%x` 与 `symbol(%x)` 共用一个编号，与 MLIR 一致）
#[derive(Default)]
struct Ids {
    dims: Vec<ValueId>,
    syms: Vec<ValueId>,
    local: Vec<(ValueId, String)>,
}

impl Ids {
    fn name(&mut self, v: ValueId, symbol: bool) -> String {
        if let Some((_, n)) = self.local.iter().find(|(x, _)| *x == v) {
            return n.clone();
        }
        let (list, c) = if symbol { (&mut self.syms, 's') } else { (&mut self.dims, 'd') };
        let k = list.iter().position(|x| *x == v).unwrap_or_else(|| {
            list.push(v);
            list.len() - 1
        });
        let n = format!("{c}{k}");
        self.local.push((v, n.clone()));
        n
    }
}

/// 一个表达式的文字，读到深度 0 的 `,` 或右括号为止（不消耗）；值换成 `d<i>` / `s<j>`
fn expr<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>, ids: &mut Ids) -> Result<String, ParseError> {
    let mut out = String::new();
    let mut depth = 0usize;
    loop {
        match p.peek() {
            None => return p.err("affine expression: unexpected end"),
            Some(b'%') => {
                let v = p.value(ssa)?;
                out.push_str(&ids.name(v, false));
                continue;
            }
            Some(b's') if p.at_lit("symbol") => {
                p.eat_kw("symbol");
                p.expect("(")?;
                let v = p.value(ssa)?;
                p.expect(")")?;
                out.push_str(&ids.name(v, true));
                continue;
            }
            Some(b'(' | b'[') => depth += 1,
            Some(b')' | b']' | b',') if depth == 0 => break,
            Some(b')' | b']') => depth -= 1,
            Some(_) => {}
        }
        out.push(char::from(p.peek().unwrap_or_default()));
        p.seek(p.pos() + 1);
    }
    if out.trim().is_empty() {
        return p.err("expected an affine expression");
    }
    Ok(out)
}

/// 由各结果的文字与编号拼出映射；操作数为维度在前、符号在后
fn finish(p: &Cursor<'_, '_>, exprs: &[String], ids: Ids) -> Result<(AffineMap, Vec<ValueId>), ParseError> {
    let names = |n: usize, c: char| (0..n).map(|k| format!("{c}{k}")).collect::<Vec<_>>().join(", ");
    let syms = if ids.syms.is_empty() { String::new() } else { format!("[{}]", names(ids.syms.len(), 's')) };
    let text = format!("({}){syms} -> ({})", names(ids.dims.len(), 'd'), exprs.join(", "));
    let Some(map) = AffineMap::parse(&text) else { return p.err(format!("invalid affine expressions `{}`", exprs.join(", "))) };
    let mut operands = ids.dims;
    operands.extend(ids.syms);
    Ok((map, operands))
}

/// 用 SSA 名写的若干表达式，读到 `close`（消耗）：`%m[` 之后的 `%i + 1, symbol(%n)]`
pub(super) fn read_exprs<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>, close: &str) -> Result<(AffineMap, Vec<ValueId>), ParseError> {
    let mut ids = Ids::default();
    let mut exprs = Vec::new();
    if !p.eat(close) {
        loop {
            exprs.push(expr(p, ssa, &mut ids)?);
            if !p.eat(",") {
                p.expect(close)?;
                break;
            }
        }
    }
    let (map, operands) = finish(p, &exprs, ids)?;
    for v in &operands {
        p.typed(ssa, *v, Ty::INDEX);
    }
    Ok((map, operands))
}

/// `affine.parallel` 的一组上（下）界 `(e, kw(e, e), ..)`（已读过 `(`，读到 `)`）：每项自成作用域，
/// `kw(..)` 内的几个表达式为一组；返回合起来的映射、操作数与每组的结果数
pub(super) fn read_grouped<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>, kw: &str) -> Result<(AffineMap, Vec<ValueId>, Vec<usize>), ParseError> {
    let mut ids = Ids::default();
    let (mut exprs, mut groups) = (Vec::new(), Vec::new());
    if !p.eat(")") {
        loop {
            ids.local.clear();
            if p.eat_kw(kw) {
                p.expect("(")?;
                let mut n = 0;
                loop {
                    exprs.push(expr(p, ssa, &mut ids)?);
                    n += 1;
                    if !p.eat(",") {
                        p.expect(")")?;
                        break;
                    }
                }
                groups.push(n);
            } else {
                exprs.push(expr(p, ssa, &mut ids)?);
                groups.push(1);
            }
            if !p.eat(",") {
                p.expect(")")?;
                break;
            }
        }
    }
    let (map, operands) = finish(p, &exprs, ids)?;
    for v in &operands {
        p.typed(ssa, *v, Ty::INDEX);
    }
    Ok((map, operands, groups))
}

/// 一个结果写成 SSA 形式：维度写操作数，符号写 `symbol(操作数)`
pub(super) fn show_expr(p: &Printer<'_>, e: &AffineExpr, dims: u32, operands: &[ValueId]) -> String {
    let (d, s) = operands.split_at((dims as usize).min(operands.len()));
    let dims: Vec<String> = d.iter().map(|v| p.value(*v)).collect();
    let syms: Vec<String> = s.iter().map(|v| format!("symbol({})", p.value(*v))).collect();
    e.show_with(&dims, &syms)
}

/// 映射的全部结果写成 SSA 形式，逗号分隔
pub(super) fn show_exprs(p: &Printer<'_>, map: &AffineMap, operands: &[ValueId]) -> String {
    map.results.iter().map(|e| show_expr(p, e, map.dims, operands)).collect::<Vec<_>>().join(", ")
}

/// 属性里的仿射映射；不是时为空映射
pub(super) fn map_of(itn: &Interners, a: Attr) -> AffineMap {
    AffineMap::of(a, itn).unwrap_or(AffineMap { dims: 0, syms: 0, results: Vec::new() })
}

/// `(%d, ..)[%s, ..]`：维度与可选的符号操作数（MLIR 的 `parseDimAndSymbolList`）；返回操作数与维数
pub(super) fn read_call<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>) -> Result<(Vec<ValueId>, usize), ParseError> {
    p.expect("(")?;
    let mut vs = p.list(")", |p| p.value(ssa))?;
    let dims = vs.len();
    vs.extend(p.opt_list("[", "]", |p| p.value(ssa))?);
    for v in &vs {
        p.typed(ssa, *v, Ty::INDEX);
    }
    Ok((vs, dims))
}

/// `(%d, ..)[%s, ..]`：前 `dims` 个为维度；没有符号时不写 `[]`
pub(super) fn show_call(p: &Printer<'_>, operands: &[ValueId], dims: usize) -> String {
    let (d, s) = operands.split_at(dims.min(operands.len()));
    let mut out = format!("({})", p.values(d));
    if !s.is_empty() {
        out.push_str(&format!("[{}]", p.values(s)));
    }
    out
}

/// `affine.for` 的一个界（MLIR 的 `parseBound`）：`%n`（单符号恒等映射）、整数（常量映射）、
/// `[kw ]#map(..)[..]`；多结果的映射必须写 `kw`（下界 `max`、上界 `min`）
pub(super) fn read_bound<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>, kw: &str) -> Result<(Attr, Vec<ValueId>), ParseError> {
    let prefixed = p.eat_kw(kw);
    if p.at(b'%') {
        let v = p.value(ssa)?;
        p.typed(ssa, v, Ty::INDEX);
        let map = AffineMap { dims: 0, syms: 1, results: vec![AffineExpr::Sym(0)] };
        return Ok((map.attr(p.interners()), vec![v]));
    }
    let a = p.attr()?;
    if let Some(map) = AffineMap::of(a, p.interners()) {
        let (operands, dims) = read_call(p, ssa)?;
        if map.dims as usize != dims || (map.dims + map.syms) as usize != operands.len() {
            return p.err("affine.for: operand count and affine map dim / symbol count must match");
        }
        if map.results.len() > 1 && !prefixed {
            return p.err(format!("affine.for: a bound map with multiple results requires `{kw}`"));
        }
        return Ok((map.attr(p.interners()), operands));
    }
    match *p.interners().attr_data(a) {
        AttrData::Int { value, .. } => Ok((AffineMap::constant(value).attr(p.interners()), Vec::new())),
        AttrData::WideInt { .. } => p.err("affine.for: an integer bound"),
        _ => p.err("expected valid affine map representation for loop bounds"),
    }
}

/// `affine.for` 的一个界的写法（MLIR 的 `printBound`）：常量映射写整数，单符号恒等映射写操作数，
/// 其余写映射与操作数（多结果时加 `kw`）
pub(super) fn show_bound(p: &Printer<'_>, itn: &Interners, map: Attr, operands: &[ValueId], kw: &str) -> String {
    let m = map_of(itn, map);
    if let [e] = &m.results[..] {
        match (e, m.dims, m.syms) {
            (AffineExpr::Const(c), 0, 0) => return format!("{c}"),
            (AffineExpr::Sym(_), 0, 1) if !operands.is_empty() => return p.value(operands[0]),
            _ => {}
        }
    }
    let prefix = if m.results.len() > 1 { format!("{kw} ") } else { String::new() };
    format!("{prefix}{}{}", Printer::attr_text(itn, map), show_call(p, operands, m.dims as usize))
}

/// `-> t` / `-> (t, u)`（MLIR 的 `printOptionalArrowTypeList`：单个非函数类型不加括号）；没有类型时为空串
pub(super) fn show_arrow(itn: &Interners, types: &[Ty]) -> String {
    match types {
        [] => String::new(),
        ts => format!(" -> {}", Printer::results_text(itn, ts)),
    }
}
