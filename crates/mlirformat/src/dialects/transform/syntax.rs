//! 手写读写的 transform op 共用的片段（MLIR 里这些 op 的格式用到 `custom<..>`）：
//!
//! - [`Form`]：读的时候把读到的 operand、结果类型、region、属性拼成 `Operation`，再经 `#[mlir::op]`
//!   生成的 `from_op` 转成结构体（属性按名字落到字段，缺省值照常补上）；
//! - [`dict`]：写 attr-dict，去掉格式里已写出的、等于缺省值的属性；
//! - `SemiFunctionType`、`DynamicIndexList`（含 scalable）、`PackedOrDynamicIndexList`、`TransformMatchDims`、
//!   `InnerTileAlignmentArray` 的读写，语义照 MLIR。

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Context, Op, Operation, Part, RegionId, StaticSingleAssignment, Sym, Ty, ValueId};

use crate::{Cursor, ParseError, Printer};

/// 拼一个 op 的各部分
pub(super) struct Form {
    op: Operation,
    ctx: Context,
    groups: Vec<u32>,
    segmented: bool,
}

impl Form {
    /// `segmented`：op 有 `AttrSizedOperandSegments`
    pub(super) fn new(ctx: &Context, name: &str, segmented: bool) -> Self {
        Form { op: Operation::new(ctx.sym(name)), ctx: ctx.clone(), groups: Vec::new(), segmented }
    }

    /// 一组 operand（单个、可选、变长都按组记个数）
    pub(super) fn operands(&mut self, vs: &[ValueId]) {
        self.op.operands_mut().extend(vs.iter().copied());
        self.groups.push(vs.len() as u32);
    }

    pub(super) fn operand(&mut self, v: ValueId) {
        self.operands(&[v]);
    }

    pub(super) fn opt_operand(&mut self, v: Option<ValueId>) {
        self.operands(v.as_slice());
    }

    /// 按顺序给全部 operand 定类型（`functional-type(operands, ..)` 的输入一侧）
    pub(super) fn operand_types(&mut self, p: &mut Cursor<'_, '_>, ssa: &mut StaticSingleAssignment<'_>, types: &[Ty]) -> Result<(), ParseError> {
        let vs = self.op.operands().to_vec();
        if vs.len() != types.len() {
            return p.err(format!("{} operands present, but expected {}", vs.len(), types.len()));
        }
        for (v, t) in vs.into_iter().zip(types) {
            p.typed(ssa, v, *t);
        }
        Ok(())
    }

    pub(super) fn results(&mut self, types: impl IntoIterator<Item = Ty>) {
        self.op.result_types_mut().extend(types);
    }

    pub(super) fn region(&mut self, r: RegionId) {
        self.op.regions_mut().push(r);
    }

    pub(super) fn attr(&mut self, name: &str, a: Attr) {
        self.op.push_attr(self.ctx.sym(name), a);
    }

    /// attr-dict 里读到的属性
    pub(super) fn attrs(&mut self, attrs: Vec<(Sym, Attr)>) {
        for (n, a) in attrs {
            self.op.push_attr(n, a);
        }
    }

    /// 动态下标列表 `[%a, 4, ..]`：静态部分记到属性 `attr`，返回动态值（由调用方按 operand 顺序加入）
    pub(super) fn index_list(&mut self, p: &mut Cursor<'_, '_>, ssa: &mut StaticSingleAssignment<'_>, attr: &'static str) -> Result<Vec<ValueId>, ParseError> {
        let l = read_index_list(p, ssa)?;
        self.attr(attr, dense_i64(&self.ctx, &l.ints));
        Ok(l.values)
    }

    /// 同 [`index_list`](Self::index_list)，另把 scalable 标记记到 `scalable`
    pub(super) fn scalable_list(&mut self, p: &mut Cursor<'_, '_>, ssa: &mut StaticSingleAssignment<'_>, attr: &'static str, scalable: &'static str) -> Result<Vec<ValueId>, ParseError> {
        let l = read_index_list(p, ssa)?;
        self.attr(attr, dense_i64(&self.ctx, &l.ints));
        self.attr(scalable, dense_i1(&self.ctx, &l.scalable));
        Ok(l.values)
    }

    /// `*(%v)` 或动态下标列表：返回 (打包的值, 动态值)；打包时静态部分为空数组
    pub(super) fn packed_list(&mut self, p: &mut Cursor<'_, '_>, ssa: &mut StaticSingleAssignment<'_>, attr: &'static str) -> Result<(Option<ValueId>, Vec<ValueId>), ParseError> {
        let (packed, l) = read_packed(p, ssa)?;
        self.attr(attr, dense_i64(&self.ctx, &l.ints));
        Ok((packed, l.values))
    }

    /// `[all]` / `[except(..)]` / `[1, 2]`：列表记到 `attr`，另有 `is_inverted`、`is_all`
    pub(super) fn match_dims(&mut self, p: &mut Cursor<'_, '_>, attr: &'static str) -> Result<(), ParseError> {
        p.expect("[")?;
        let (vs, inverted, all) = read_match_dims(p)?;
        p.expect("]")?;
        self.attr(attr, dense_i64(&self.ctx, &vs));
        if inverted {
            self.attr("is_inverted", Attr::UNIT);
        }
        if all {
            self.attr("is_all", Attr::UNIT);
        }
        Ok(())
    }

    /// 可选的 `kw = [Equal, ..]`（`inner_tile_alignments`）
    pub(super) fn alignments(&mut self, p: &mut Cursor<'_, '_>) -> Result<(), ParseError> {
        if p.eat_kw("inner_tile_alignments") {
            p.expect("=")?;
            let a = read_alignments(p)?;
            self.attr("inner_tile_alignments", a);
        }
        Ok(())
    }

    /// 可选的 `kw = [1, 0]`（整数数组属性，`width` 位）
    pub(super) fn opt_ints(&mut self, p: &mut Cursor<'_, '_>, kw: &'static str, width: u32) -> Result<(), ParseError> {
        if p.eat_kw(kw) {
            p.expect("=")?;
            let a = read_ints(p, width)?;
            self.attr(kw, a);
        }
        Ok(())
    }

    /// attr-dict（可选的 `{..}`）
    pub(super) fn read_dict(&mut self, p: &mut Cursor<'_, '_>) -> Result<(), ParseError> {
        let a = p.opt_dict()?;
        self.attrs(a);
        Ok(())
    }

    /// `: (operand 类型, ..) -> 结果类型`（`functional-type(operands, results)`）
    pub(super) fn read_fn(&mut self, p: &mut Cursor<'_, '_>, ssa: &mut StaticSingleAssignment<'_>) -> Result<(), ParseError> {
        p.expect(":")?;
        let f = p.fn_ty()?;
        self.operand_types(p, ssa, &f.0)?;
        self.results(f.1);
        Ok(())
    }

    /// `: t, u, ..`：全部 operand 的类型（`type(operands)`）
    pub(super) fn read_operand_types(&mut self, p: &mut Cursor<'_, '_>, ssa: &mut StaticSingleAssignment<'_>) -> Result<(), ParseError> {
        p.expect(":")?;
        let mut ts = vec![p.ty()?];
        while p.eat(",") {
            ts.push(p.ty()?);
        }
        self.operand_types(p, ssa, &ts)
    }

    /// 转成结构体；属性不合法时报错
    pub(super) fn finish<T: Op>(mut self, ssa: &StaticSingleAssignment<'_>, p: &Cursor<'_, '_>) -> Result<T, ParseError> {
        let ctx = ssa.ctx();
        if self.segmented {
            // 分组大小直接给 op（`from_op` 按它分组，不经分段属性，也就不会混进可丢弃属性）
            self.op.set_group_sizes(Part::Operands, self.groups);
        }
        match T::from_op(&self.op, ctx) {
            Some(t) => Ok(t),
            None => p.err(format!("`{}`: invalid attributes or types", ctx.sym_str(self.op.name()))),
        }
    }
}

/// attr-dict：properties 与可丢弃属性合起来按名字排序，去掉 `elided`（格式里已写出的）、分组大小，
/// 以及等于缺省值的（`defaults`：名字与缺省值的文字）；`kw` 时前面写 ` attributes`。`s` 由 `T` 建出
pub(super) fn dict<T: Op>(p: &Printer<'_>, ctx: &Context, s: &Operation, elided: &[&str], defaults: &[(&str, &str)], kw: bool) -> String {
    let shown = |&(n, a): &(&str, Attr)| {
        if elided.contains(&n) || n == "operandSegmentSizes" || n == "resultSegmentSizes" {
            return false;
        }
        match defaults.iter().find(|(d, _)| *d == n) {
            Some((_, text)) => crate::Cursor::parse_attr(ctx, text).ok() != Some(a),
            None => true,
        }
    };
    let mut all: Vec<(Sym, Attr)> = s.named::<T>(ctx).filter(shown).map(|(n, a)| (ctx.sym(n), a)).collect();
    all.sort_by_key(|a| ctx.sym_str(a.0));
    if kw { p.attributes(ctx, &all, &[]) } else { p.attr_dict(ctx, &all, &[]) }
}

// ---- SemiFunctionType ----

/// `t` 或 `(t) -> r` / `(t) -> (r, ..)`（MLIR 的 `parseSemiFunctionType`）；`optional`：结果可以不写
pub(super) fn read_semi(p: &mut Cursor<'_, '_>, optional: bool) -> Result<(Ty, Vec<Ty>), ParseError> {
    let paren = p.eat("(");
    if !optional && !paren {
        return p.err("expected `(`");
    }
    let arg = p.ty()?;
    if !paren {
        return Ok((arg, Vec::new()));
    }
    p.expect(")")?;
    p.expect("->")?;
    let results = if p.eat("(") { p.list(")", Cursor::ty)? } else { vec![p.ty()?] };
    Ok((arg, results))
}

/// MLIR 的 `printSemiFunctionType`：没有结果时只写参数类型
pub(super) fn show_semi(ctx: &Context, arg: Ty, results: &[Ty]) -> String {
    let arg = Printer::ty(ctx, arg);
    match results {
        [] => arg,
        [r] => format!("({arg}) -> {}", Printer::ty(ctx, *r)),
        rs => format!("({arg}) -> ({})", Printer::tys(ctx, rs.iter().copied())),
    }
}

/// ` : (a, ..) -> r`：全部 operand 与结果的类型（`functional-type(operands, results)`；单个非函数结果不加括号）
pub(super) fn show_fn(ssa: &StaticSingleAssignment<'_>, s: &Operation) -> String {
    format!(" : {}", Printer::signature(ssa.ctx(), &types_of(ssa, s.operands()), s.result_types()))
}

/// ` : t, u`：全部 operand 的类型（`type(operands)`）
pub(super) fn show_operand_types(ssa: &StaticSingleAssignment<'_>, s: &Operation) -> String {
    format!(" : {}", Printer::tys(ssa.ctx(), types_of(ssa, s.operands())))
}

// ---- `$target attr-dict : custom<SemiFunctionType>(..)` ----

/// 读 `%target {attrs} : semi`
pub(super) fn parse_semi_op<T: Op>(p: &mut Cursor<'_, '_>, ssa: &mut StaticSingleAssignment<'_>, name: &str, optional: bool) -> Result<T, ParseError> {
    let mut f = Form::new(p.ctx(), name, false);
    let v = p.value(ssa)?;
    f.operand(v);
    f.read_dict(p)?;
    p.expect(":")?;
    let (arg, results) = read_semi(p, optional)?;
    p.typed(ssa, v, arg);
    f.results(results);
    f.finish(ssa, p)
}

/// 写 ` %target {attrs} : semi`；`defaults` 同 [`dict`]
pub(super) fn print_semi_op<T: Op>(p: &Printer<'_>, ssa: &StaticSingleAssignment<'_>, op: &T, defaults: &[(&str, &str)]) -> String {
    let ctx = ssa.ctx();
    let s = op.to_op(ctx);
    let target = s.operands()[0];
    format!(" {}{} : {}", p.value(target), dict::<T>(p, ctx, &s, &[], defaults, false), show_semi(ctx, ssa.value(target).ty(), s.result_types()))
}

// ---- 整数数组 ----

/// `array<i64: ..>`
pub(super) fn dense_i64(ctx: &Context, vs: &[i64]) -> Attr {
    dense(ctx, 64, vs)
}

/// `array<iN: ..>`
fn dense(ctx: &Context, width: u32, vs: &[i64]) -> Attr {
    ctx.attr(AttrData::DenseArray { elem: ctx.int(width), values: vs.into() })
}

/// 整数数组属性的 custom 形式 `[1, 0]`（`width` 位）
pub(super) fn read_ints(p: &mut Cursor<'_, '_>, width: u32) -> Result<Attr, ParseError> {
    p.expect("[")?;
    let vs: Vec<i64> = p.list("]", signed)?;
    Ok(dense(p.ctx(), width, &vs))
}

pub(super) fn show_ints(ctx: &Context, a: Attr) -> String {
    let vs: Vec<String> = ints(ctx, Some(a)).iter().map(|v| format!("{v}")).collect();
    format!("[{}]", vs.join(", "))
}

/// `array<i1: ..>`
fn dense_i1(ctx: &Context, vs: &[bool]) -> Attr {
    ctx.attr(AttrData::DenseArray { elem: Ty::I1, values: vs.iter().map(|&v| i64::from(v)).collect() })
}

/// `array<..>` 的整数元素；不是时为空
pub(super) fn ints(ctx: &Context, a: Option<Attr>) -> &[i64] {
    match a.map(|a| ctx.attr_data(a)) {
        Some(AttrData::DenseArray { values, .. }) => values,
        _ => &[],
    }
}

/// `array<i1: ..>` 的元素
pub(super) fn bools(ctx: &Context, a: Option<Attr>) -> Vec<bool> {
    ints(ctx, a).iter().map(|&v| v != 0).collect()
}

// ---- DynamicIndexList ----

/// `[%a, 4, [8], ..]`：动态值（静态数组里记 `i64::MIN`）、整数与 scalable 标记（`[..]` 包住的一项）
pub(super) struct IndexList {
    pub values: Vec<ValueId>,
    pub ints: Vec<i64>,
    pub scalable: Vec<bool>,
}

/// MLIR 的 `parseDynamicIndexList`（方括号）
pub(super) fn read_index_list(p: &mut Cursor<'_, '_>, ssa: &mut StaticSingleAssignment<'_>) -> Result<IndexList, ParseError> {
    let mut out = IndexList { values: Vec::new(), ints: Vec::new(), scalable: Vec::new() };
    p.expect("[")?;
    if p.eat("]") {
        return Ok(out);
    }
    loop {
        p.ws();
        let scalable = p.eat("[");
        if p.at(b'%') {
            out.values.push(p.value(ssa)?);
            out.ints.push(i64::MIN);
        } else {
            out.ints.push(signed(p)?);
        }
        if scalable {
            p.expect("]")?;
        }
        out.scalable.push(scalable);
        if !p.eat(",") {
            p.expect("]")?;
            return Ok(out);
        }
    }
}

/// MLIR 的 `printDynamicIndexList`；`scalable` 为空时都不是 scalable
pub(super) fn show_index_list(p: &Printer<'_>, values: &[ValueId], ints: &[i64], scalable: &[bool]) -> String {
    let mut vs = values.iter();
    let parts: Vec<String> = ints
        .iter()
        .enumerate()
        .map(|(k, n)| {
            let item = if *n == i64::MIN { vs.next().map_or_else(String::new, |v| p.value(*v)) } else { format!("{n}") };
            if scalable.get(k).copied().unwrap_or(false) { format!("[{item}]") } else { item }
        })
        .collect();
    format!("[{}]", parts.join(", "))
}

// ---- PackedOrDynamicIndexList ----

/// `*(%packed)` 或动态下标列表（MLIR 的 `parsePackedOrDynamicIndexList`，不带类型）
pub(super) fn read_packed(p: &mut Cursor<'_, '_>, ssa: &mut StaticSingleAssignment<'_>) -> Result<(Option<ValueId>, IndexList), ParseError> {
    if p.eat("*") {
        p.expect("(")?;
        let v = p.value(ssa)?;
        p.expect(")")?;
        return Ok((Some(v), IndexList { values: Vec::new(), ints: Vec::new(), scalable: Vec::new() }));
    }
    Ok((None, read_index_list(p, ssa)?))
}

pub(super) fn show_packed(p: &Printer<'_>, packed: Option<ValueId>, values: &[ValueId], ints: &[i64]) -> String {
    match packed {
        Some(v) => format!("*({})", p.value(v)),
        None => show_index_list(p, values, ints, &[]),
    }
}

// ---- TransformMatchDims ----

/// `all`、`except(1, 2)` 或 `1, 2`：(列表, 取反, 全部)（MLIR 的 `parseTransformMatchDims`）
pub(super) fn read_match_dims(p: &mut Cursor<'_, '_>) -> Result<(Vec<i64>, bool, bool), ParseError> {
    if p.eat_kw("all") {
        return Ok((Vec::new(), false, true));
    }
    let inverted = p.eat_kw("except");
    if inverted {
        p.expect("(")?;
    }
    let mut vs = vec![signed(p)?];
    while p.eat(",") {
        vs.push(signed(p)?);
    }
    if inverted {
        p.expect(")")?;
    }
    Ok((vs, inverted, false))
}

pub(super) fn show_match_dims(vs: &[i64], inverted: bool, all: bool) -> String {
    if all {
        return String::from("all");
    }
    let list = vs.iter().map(|v| format!("{v}")).collect::<Vec<_>>().join(", ");
    if inverted { format!("except({list})") } else { list }
}

// ---- InnerTileAlignmentArray ----

const ALIGNMENTS: [&str; 3] = ["Unknown", "Multiple", "Equal"];

/// `[Equal, Multiple, ..]`（MLIR 的 `parseInnerTileAlignmentArray`）
pub(super) fn read_alignments(p: &mut Cursor<'_, '_>) -> Result<Attr, ParseError> {
    p.expect("[")?;
    let words = p.list("]", |p| p.ident())?;
    let mut vs = Vec::new();
    for w in words {
        match ALIGNMENTS.iter().position(|a| *a == w) {
            Some(k) => vs.push(k as i64),
            None => return p.err(format!("expected one of 'Unknown', 'Multiple' or 'Equal', but got '{w}'")),
        }
    }
    Ok(dense_i64(p.ctx(), &vs))
}

fn show_alignments(ctx: &Context, a: Attr) -> String {
    let words: Vec<&str> = ints(ctx, Some(a)).iter().map(|v| usize::try_from(*v).ok().and_then(|k| ALIGNMENTS.get(k)).copied().unwrap_or("Unknown")).collect();
    format!("[{}]", words.join(", "))
}

/// 一组 operand 的类型
pub(super) fn types_of(ssa: &StaticSingleAssignment<'_>, vs: &[ValueId]) -> Vec<Ty> {
    vs.iter().map(|v| ssa.value(*v).ty()).collect()
}

/// ` kw = [..]`：属性有值时
pub(super) fn show_opt_ints(ctx: &Context, kw: &str, a: Option<Attr>) -> String {
    a.map_or_else(String::new, |a| format!(" {kw} = {}", show_ints(ctx, a)))
}

/// ` inner_tile_alignments = [..]`：属性有值时
pub(super) fn show_opt_alignments(ctx: &Context, a: Option<Attr>) -> String {
    a.map_or_else(String::new, |a| format!(" inner_tile_alignments = {}", show_alignments(ctx, a)))
}

/// 动态下标列表（静态部分取自属性 `a`）
pub(super) fn show_list(p: &Printer<'_>, ctx: &Context, values: &[ValueId], a: Option<Attr>) -> String {
    show_index_list(p, values, ints(ctx, a), &[])
}

/// `[%a, 4]` 部分 + match dims
pub(super) fn show_dims(ctx: &Context, list: Attr, inverted: bool, all: bool) -> String {
    format!("[{}]", show_match_dims(ints(ctx, Some(list)), inverted, all))
}

/// 整数，可带负号（MLIR 的 `parseInteger`）
pub(super) fn signed(p: &mut Cursor<'_, '_>) -> Result<i64, ParseError> {
    let neg = p.eat("-");
    let n: i64 = p.number()?;
    Ok(if neg { -n } else { n })
}

/// 可有可无的 `%v : t`
pub fn opt_typed(p: &mut Cursor<'_, '_>, ssa: &mut StaticSingleAssignment<'_>) -> Result<Option<ValueId>, ParseError> {
    if !p.at(b'%') {
        return Ok(None);
    }
    let v = p.value(ssa)?;
    p.expect(":")?;
    read_types(p, ssa, &[v])?;
    Ok(Some(v))
}

/// `vs` 各自的类型，以逗号分隔
pub fn read_types(p: &mut Cursor<'_, '_>, ssa: &mut StaticSingleAssignment<'_>, vs: &[ValueId]) -> Result<(), ParseError> {
    let types = p.types()?;
    if types.len() != vs.len() {
        return p.err(format!("expected {} types, but got {}", vs.len(), types.len()));
    }
    vs.iter().zip(types).for_each(|(&v, t)| p.typed(ssa, v, t));
    Ok(())
}

/// ` %v, .. : t, ..`；没有值时为空串
pub fn show_typed(p: &Printer<'_>, ssa: &StaticSingleAssignment<'_>, vs: &[ValueId]) -> String {
    if vs.is_empty() { String::new() } else { format!(" {} : {}", p.values(vs), Printer::tys(ssa.ctx(), types_of(ssa, vs))) }
}

/// ` -> t, ..`；没有类型时为空串
pub fn arrow(ctx: &Context, types: &[Ty]) -> String {
    if types.is_empty() { String::new() } else { format!(" -> {}", Printer::tys(ctx, types.iter().copied())) }
}
