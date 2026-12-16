//! 手写读写的 transform op 共用的片段（MLIR 里这些 op 的格式用到 `custom<..>`）：
//!
//! - [`Form`]：读的时候把读到的 operand、结果类型、region、属性拼成 `Operation`，再经 `#[mlir::op]`
//!   生成的 `TryFrom` 转成结构体（属性按名字落到字段，缺省值照常补上）；
//! - [`dict`]：写 attr-dict，去掉格式里已写出的、等于缺省值的属性；
//! - `SemiFunctionType`、`DynamicIndexList`（含 scalable）、`PackedOrDynamicIndexList`、`TransformMatchDims`、
//!   `InnerTileAlignmentArray` 的读写，语义照 MLIR。

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attribute, NamedAttr, Op, Operation, OperationState, Signedness, Str, Type, ValueId};

use crate::{Cursor, ParseError, Printer, SsaCfg};

/// 拼一个 op 的各部分
pub(super) struct Form<'a> {
    op: Operation<'a>,
    /// 结果类型：转成结构体时（[`finish`](Self::finish)）才驻留进 op
    results: Vec<Type<'a>>,
    groups: Vec<u32>,
    segmented: bool,
}

impl<'a> Form<'a> {
    /// `segmented`：op 有 `AttrSizedOperandSegments`
    pub(super) fn new(name: &'static str, segmented: bool) -> Self {
        Form { op: Operation::new(name), results: Vec::new(), groups: Vec::new(), segmented }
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
    pub(super) fn operand_types(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>, types: &[Type<'a>]) -> Result<(), ParseError> {
        let vs = self.op.operands().to_vec();
        if vs.len() != types.len() {
            return p.err(format!("{} operands present, but expected {}", vs.len(), types.len()));
        }
        for (v, t) in vs.into_iter().zip(types) {
            p.typed(ssa, v, t.clone());
        }
        Ok(())
    }

    pub(super) fn results(&mut self, types: impl IntoIterator<Item = Type<'a>>) {
        self.results.extend(types);
    }

    pub(super) fn region(&mut self, r: mlircontext::RegionId) {
        self.op.regions_mut().push(r);
    }

    pub(super) fn attr(&mut self, name: &'static str, a: Attribute<'a>) {
        self.op.attrs_mut().push(mlircontext::NamedAttr::of(name, a));
    }

    /// attr-dict 里读到的属性
    pub(super) fn attrs(&mut self, attrs: Vec<NamedAttr<'a>>) {
        self.op.attrs_mut().extend(attrs);
    }

    /// 动态下标列表 `[%a, 4, ..]`：静态部分记到属性 `attr`，返回动态值（由调用方按 operand 顺序加入）
    pub(super) fn index_list(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>, attr: &'static str) -> Result<Vec<ValueId>, ParseError> {
        let l = read_index_list(p, ssa)?;
        self.attr(attr, dense_i64(&l.ints));
        Ok(l.values)
    }

    /// 同 [`index_list`](Self::index_list)，另把 scalable 标记记到 `scalable`
    pub(super) fn scalable_list(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>, attr: &'static str, scalable: &'static str) -> Result<Vec<ValueId>, ParseError> {
        let l = read_index_list(p, ssa)?;
        self.attr(attr, dense_i64(&l.ints));
        self.attr(scalable, dense_i1(&l.scalable));
        Ok(l.values)
    }

    /// `*(%v)` 或动态下标列表：返回 (打包的值, 动态值)；打包时静态部分为空数组
    pub(super) fn packed_list(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>, attr: &'static str) -> Result<(Option<ValueId>, Vec<ValueId>), ParseError> {
        let (packed, l) = read_packed(p, ssa)?;
        self.attr(attr, dense_i64(&l.ints));
        Ok((packed, l.values))
    }

    /// `[all]` / `[except(..)]` / `[1, 2]`：列表记到 `attr`，另有 `is_inverted`、`is_all`
    pub(super) fn match_dims(&mut self, p: &mut Cursor<'_, 'a>, attr: &'static str) -> Result<(), ParseError> {
        p.expect("[")?;
        let (vs, inverted, all) = read_match_dims(p)?;
        p.expect("]")?;
        self.attr(attr, dense_i64(&vs));
        if inverted {
            self.attr("is_inverted", Attribute::Unit);
        }
        if all {
            self.attr("is_all", Attribute::Unit);
        }
        Ok(())
    }

    /// 可选的 `kw = [Equal, ..]`（`inner_tile_alignments`）
    pub(super) fn alignments(&mut self, p: &mut Cursor<'_, 'a>) -> Result<(), ParseError> {
        if p.eat_kw("inner_tile_alignments") {
            p.expect("=")?;
            let a = read_alignments(p)?;
            self.attr("inner_tile_alignments", a);
        }
        Ok(())
    }

    /// 可选的 `kw = [1, 0]`（整数数组属性，`width` 位）
    pub(super) fn opt_ints(&mut self, p: &mut Cursor<'_, 'a>, kw: &'static str, width: u32) -> Result<(), ParseError> {
        if p.eat_kw(kw) {
            p.expect("=")?;
            let a = read_ints(p, width)?;
            self.attr(kw, a);
        }
        Ok(())
    }

    /// attr-dict（可选的 `{..}`）
    pub(super) fn read_dict(&mut self, p: &mut Cursor<'_, 'a>) -> Result<(), ParseError> {
        let a = p.opt_dict()?;
        self.attrs(a);
        Ok(())
    }

    /// `: (operand 类型, ..) -> 结果类型`（`functional-type(operands, results)`）
    pub(super) fn read_fn(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>) -> Result<(), ParseError> {
        p.expect(":")?;
        let f = p.fn_ty()?;
        self.operand_types(p, ssa, &f.inputs)?;
        self.results(f.results);
        Ok(())
    }

    /// `: t, u, ..`：全部 operand 的类型（`type(operands)`）
    pub(super) fn read_operand_types(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>) -> Result<(), ParseError> {
        p.expect(":")?;
        let mut ts = vec![p.ty()?];
        while p.eat(",") {
            ts.push(p.ty()?);
        }
        self.operand_types(p, ssa, &ts)
    }

    /// 转成结构体；属性不合法时报错
    pub(super) fn finish<T: Op<'a>>(mut self, ssa: &SsaCfg<'a>, p: &Cursor<'_, 'a>) -> Result<T, ParseError> {
        let itn = ssa.interners();
        self.op.result_types_mut().extend(self.results.iter().map(|t| itn.legacy_ty(t)));
        if self.segmented {
            // 分组大小放进 properties（`from_op` 从那里读，不会混进可丢弃属性）
            let sizes: Vec<usize> = self.groups.iter().map(|n| *n as usize).collect();
            *self.op.props_mut() = vec![mlircontext::NamedAttr::of("operandSegmentSizes", mlircontext::Attribute::dense_i32(&sizes))];
        }
        let name = self.op.name().clone();
        T::from_op(&self.op, itn).map_or_else(|_| p.err(format!("`{}`: invalid attributes or types", &*name)), Ok)
    }
}

/// attr-dict：properties 与可丢弃属性合起来按名字排序，去掉 `elided`（格式里已写出的）、分组大小，
/// 以及等于缺省值的（`defaults`：名字与缺省值的文字）；`kw` 时前面写 ` attributes`
pub(super) fn dict(p: &Printer<'_>, s: &OperationState<'_>, elided: &[&str], defaults: &[(&str, &str)], kw: bool) -> String {
    let mut all: Vec<NamedAttr<'_>> = s.props.clone();
    all.extend(s.attrs.iter().cloned());
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all.retain(|a| {
        let n = &*a.name;
        if elided.contains(&n) || n == "operandSegmentSizes" || n == "resultSegmentSizes" {
            return false;
        }
        match defaults.iter().find(|(d, _)| *d == n) {
            Some((_, text)) => crate::text::parse_attr(text).ok().as_ref() != a.value.as_ref(),
            None => true,
        }
    });
    if kw { p.attributes(&all, &[]) } else { p.attr_dict(&all, &[]) }
}

// ---- SemiFunctionType ----

/// `t` 或 `(t) -> r` / `(t) -> (r, ..)`（MLIR 的 `parseSemiFunctionType`）；`optional`：结果可以不写
pub(super) fn read_semi<'a>(p: &mut Cursor<'_, 'a>, optional: bool) -> Result<(Type<'a>, Vec<Type<'a>>), ParseError> {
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
pub(super) fn show_semi(arg: &Type<'_>, results: &[Type<'_>]) -> String {
    match results {
        [] => format!("{arg}"),
        [r] => format!("({arg}) -> {r}"),
        rs => format!("({arg}) -> ({})", mlircontext::Type::join(rs)),
    }
}

/// ` : (a, ..) -> r`：全部 operand 与结果的类型（`functional-type(operands, results)`；单个非函数结果不加括号）
pub(super) fn show_fn(ssa: &SsaCfg<'_>, s: &OperationState<'_>) -> String {
    let ins = types_of(ssa, &s.operands.to_vec());
    let outs: Vec<Type<'_>> = s.results.iter().map(|r| r.get(ssa.interners()).clone()).collect();
    let outs = match &outs[..] {
        [t] if !matches!(t, Type::Function(_)) => format!("{t}"),
        ts => format!("({})", mlircontext::Type::join(ts)),
    };
    format!(" : ({}) -> {outs}", mlircontext::Type::join(&ins))
}

/// ` : t, u`：全部 operand 的类型（`type(operands)`）
pub(super) fn show_operand_types(ssa: &SsaCfg<'_>, s: &OperationState<'_>) -> String {
    format!(" : {}", mlircontext::Type::join(&types_of(ssa, &s.operands.to_vec())))
}

// ---- `$target attr-dict : custom<SemiFunctionType>(..)` ----

/// 读 `%target {attrs} : semi`
pub(super) fn parse_semi_op<'a, T: Op<'a>>(p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>, name: &'static str, optional: bool) -> Result<T, ParseError> {
    let mut f = Form::new(name, false);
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
pub(super) fn print_semi_op(p: &Printer<'_>, ssa: &SsaCfg<'_>, s: &OperationState<'_>, defaults: &[(&str, &str)]) -> String {
    let target = s.operands.to_vec()[0];
    let results: Vec<Type<'_>> = s.results.iter().map(|r| r.get(ssa.interners()).clone()).collect();
    format!(" {}{} : {}", p.value(target), dict(p, s, &[], defaults, false), show_semi(ssa.value(target).ty(), &results))
}

// ---- 整数数组 ----

/// `array<i64: ..>`
pub(super) fn dense_i64(vs: &[i64]) -> Attribute<'static> {
    dense(64, vs)
}

/// `array<iN: ..>`
pub(super) fn dense(width: u32, vs: &[i64]) -> Attribute<'static> {
    let ty = Type::Integer { signedness: Signedness::Signless, width };
    Attribute::DenseArray { ty, values: vs.iter().map(|v| Str::from(format!("{v}"))).collect::<Vec<_>>().into() }
}

/// 整数数组属性的 custom 形式 `[1, 0]`（`width` 位）
pub(super) fn read_ints(p: &mut Cursor<'_, '_>, width: u32) -> Result<Attribute<'static>, ParseError> {
    p.expect("[")?;
    let vs: Vec<i64> = p.list("]", signed)?;
    Ok(dense(width, &vs))
}

pub(super) fn show_ints(a: &Attribute<'_>) -> String {
    let vs: Vec<String> = ints(Some(a)).iter().map(|v| format!("{v}")).collect();
    format!("[{}]", vs.join(", "))
}

/// `v : iN` 整数属性
pub(super) fn int(width: u32, v: i64) -> Attribute<'static> {
    Attribute::of_int(v as i128, Type::Integer { signedness: Signedness::Signless, width })
}

/// 整数属性的值
pub(super) fn int_of(a: &Attribute<'_>) -> Option<i64> {
    match a {
        Attribute::Int { lit, .. } => lit.trim().parse().ok(),
        _ => None,
    }
}

/// `array<i1: ..>`
pub(super) fn dense_i1(vs: &[bool]) -> Attribute<'static> {
    let i1 = Type::Integer { signedness: Signedness::Signless, width: 1 };
    Attribute::DenseArray { ty: i1, values: vs.iter().map(|v| Str::from(if *v { "true" } else { "false" })).collect::<Vec<_>>().into() }
}

/// `array<..>` 的整数元素；不是时为空
pub(super) fn ints(a: Option<&Attribute<'_>>) -> Vec<i64> {
    match a {
        Some(Attribute::DenseArray { values, .. }) => values.iter().filter_map(|v| v.trim().parse().ok()).collect(),
        _ => Vec::new(),
    }
}

/// `array<i1: ..>` 的元素
pub(super) fn bools(a: Option<&Attribute<'_>>) -> Vec<bool> {
    match a {
        Some(Attribute::DenseArray { values, .. }) => values.iter().map(|v| matches!(v.trim(), "true" | "1")).collect(),
        _ => Vec::new(),
    }
}

// ---- DynamicIndexList ----

/// `[%a, 4, [8], ..]`：动态值（静态数组里记 `i64::MIN`）、整数与 scalable 标记（`[..]` 包住的一项）
pub(super) struct IndexList {
    pub values: Vec<ValueId>,
    pub ints: Vec<i64>,
    pub scalable: Vec<bool>,
}

/// MLIR 的 `parseDynamicIndexList`（方括号）
pub(super) fn read_index_list<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>) -> Result<IndexList, ParseError> {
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
pub(super) fn read_packed<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>) -> Result<(Option<ValueId>, IndexList), ParseError> {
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
pub(super) fn read_alignments(p: &mut Cursor<'_, '_>) -> Result<Attribute<'static>, ParseError> {
    p.expect("[")?;
    let words = p.list("]", |p| p.ident())?;
    let mut vs = Vec::new();
    for w in words {
        match ALIGNMENTS.iter().position(|a| *a == w) {
            Some(k) => vs.push(k as i64),
            None => return p.err(format!("expected one of 'Unknown', 'Multiple' or 'Equal', but got '{w}'")),
        }
    }
    Ok(dense_i64(&vs))
}

pub(super) fn show_alignments(a: &Attribute<'_>) -> String {
    let words: Vec<&str> = ints(Some(a)).iter().map(|v| usize::try_from(*v).ok().and_then(|k| ALIGNMENTS.get(k)).copied().unwrap_or("Unknown")).collect();
    format!("[{}]", words.join(", "))
}

/// 一组 operand 的类型
pub(super) fn types_of<'s>(ssa: &'s SsaCfg<'_>, vs: &[ValueId]) -> Vec<Type<'s>> {
    vs.iter().map(|v| ssa.value(*v).ty().clone()).collect()
}

/// ` kw = [..]`：属性有值时
pub(super) fn show_opt_ints(kw: &str, a: &Option<Attribute<'_>>) -> String {
    a.as_ref().map_or_else(String::new, |a| format!(" {kw} = {}", show_ints(a)))
}

/// ` inner_tile_alignments = [..]`：属性有值时
pub(super) fn show_opt_alignments(a: &Option<Attribute<'_>>) -> String {
    a.as_ref().map_or_else(String::new, |a| format!(" inner_tile_alignments = {}", show_alignments(a)))
}

/// 动态下标列表（静态部分取自属性 `a`）
pub(super) fn show_list(p: &Printer<'_>, values: &[ValueId], a: Option<&Attribute<'_>>) -> String {
    show_index_list(p, values, &ints(a), &[])
}

/// `[%a, 4]` 部分 + match dims
pub(super) fn show_dims(list: &Attribute<'_>, inverted: bool, all: bool) -> String {
    format!("[{}]", show_match_dims(&ints(Some(list)), inverted, all))
}

/// 整数，可带负号（MLIR 的 `parseInteger`）
pub(super) fn signed(p: &mut Cursor<'_, '_>) -> Result<i64, ParseError> {
    let neg = p.eat("-");
    let n: i64 = p.number()?;
    Ok(if neg { -n } else { n })
}
