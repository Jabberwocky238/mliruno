//! 命名 op 共用的 custom 形式（MLIR 的 `parseNamedStructuredOp` / `printNamedStructuredOp`）：
//! `[indexing_maps = [..]] {attrs} ins(%a, .. : t, ..) outs(%c, .. : t, ..) [-> t / (t, ..)]`。

use mlircontext::{Attr, AttrData, AttrTrait, Context, Interners, OpId, RegionId, StaticSingleAssignment, Sym, Ty, ValueId};

use crate::{AffineExpr, AffineMap, Body, Cursor, ParseError, Printer, Shaped};

/// 读到的命名 op 的各部分
pub struct Named {
    /// `indexing_maps = [..]`（没写时为 `None`）
    pub maps: Option<Attr>,
    pub inputs: Vec<ValueId>,
    pub inputs_ty: Vec<Ty>,
    pub outputs: Vec<ValueId>,
    pub outputs_ty: Vec<Ty>,
    pub attrs: Vec<(Sym, Attr)>,
    pub results: Vec<Ty>,
}

impl Named {
    /// 取出属性 `name`（命名 op 自己的 property，如 `cast`）；只写名字、没有值的取掉后为 `None`
    pub fn take(&mut self, itn: &Interners, name: &str) -> Option<Attr> {
        let at = self.attrs.iter().position(|a| itn.sym_str(a.0) == name)?;
        Some(self.attrs.remove(at).1).filter(|a| *a != Attr::UNIT)
    }

    /// 全部操作数类型（`ins` 再 `outs`）
    pub fn operand_types(&self) -> Vec<Ty> {
        self.inputs_ty.iter().chain(&self.outputs_ty).copied().collect()
    }
}

/// `ins(%a, %b : t, u)` / `outs(..)` 的括号部分
fn operands<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>) -> Result<(Vec<ValueId>, Vec<Ty>), ParseError> {
    p.expect("(")?;
    if p.eat(")") {
        return Ok((Vec::new(), Vec::new()));
    }
    let values = p.values(ssa)?;
    p.expect(":")?;
    let types: Vec<Ty> = p.types()?;
    p.expect(")")?;
    if values.len() != types.len() {
        return p.err("as many types as operands");
    }
    for (v, t) in values.iter().zip(&types) {
        p.typed(ssa, *v, *t);
    }
    Ok((values, types))
}

/// 只读 `ins(..) outs(..)`（后面紧跟函数体 region 的 op 用，如 `linalg.generic`）
#[allow(clippy::type_complexity)]
pub fn parse_ins_outs<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>) -> Result<(Vec<ValueId>, Vec<Ty>, Vec<ValueId>, Vec<Ty>), ParseError> {
    let (inputs, inputs_ty) = if p.eat_kw("ins") { operands(p, ssa)? } else { (Vec::new(), Vec::new()) };
    let (outputs, outputs_ty) = if p.eat_kw("outs") { operands(p, ssa)? } else { (Vec::new(), Vec::new()) };
    Ok((inputs, inputs_ty, outputs, outputs_ty))
}

pub fn parse<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>) -> Result<Named, ParseError> {
    let maps = if p.eat_kw("indexing_maps") {
        p.expect("=")?;
        Some(p.attr()?)
    } else {
        None
    };
    let mut attrs = p.opt_dict()?;
    let (inputs, inputs_ty, outputs, outputs_ty) = parse_ins_outs(p, ssa)?;
    attrs.extend(p.opt_dict()?);
    let results = if p.eat("->") { p.arrow_types()? } else { Vec::new() };
    Ok(Named { maps, inputs, inputs_ty, outputs, outputs_ty, attrs, results })
}

/// ` ins(%a, %b : t, u)`；没有操作数时为空串
fn print_operands(p: &Printer<'_>, ssa: &StaticSingleAssignment<'_>, kw: &str, vs: &[ValueId]) -> String {
    if vs.is_empty() {
        return String::new();
    }
    format!(" {kw}({} : {})", p.values(vs), Printer::types_text(ssa.cfg().interners(), vs.iter().map(|v| ssa.value(*v).ty())))
}

/// 打印：`maps` 只在与缺省值不同时写出；`props` 是命名 op 自己写进 attr-dict 的 property（如 `cast`）
pub fn print(p: &Printer<'_>, ssa: &StaticSingleAssignment<'_>, maps: Option<Attr>, props: &[(Sym, Attr)], attrs: &[(Sym, Attr)], inputs: &[ValueId], outputs: &[ValueId], results: &[Ty]) -> String {
    let itn = ssa.cfg().interners();
    let mut out = String::new();
    if let Some(m) = maps {
        out.push_str(&format!(" indexing_maps = {}", Printer::attr_text(itn, m)));
    }
    // 校验时缓存的 maps 不打印（同 MLIR）
    let mut all: Vec<(Sym, Attr)> = props.iter().chain(attrs).filter(|a| itn.sym_str(a.0) != "linalg.memoized_indexing_maps").copied().collect();
    all.sort_by_key(|a| itn.sym_str(a.0));
    out.push_str(&p.attr_dict(itn, &all, &[]));
    out.push_str(&print_operands(p, ssa, "ins", inputs));
    out.push_str(&print_operands(p, ssa, "outs", outputs));
    match results {
        [] => {}
        [t] => out.push_str(&format!(" -> {}", Printer::type_text(itn, *t))),
        ts => out.push_str(&format!(" -> ({})", Printer::types_text(itn, ts.iter().copied()))),
    }
    out
}

/// 命名 op 的结构化部件（MLIR `LinalgStructuredInterface` 里改写成 `linalg.generic` 要用的部分），由
/// `#[mlir::linalg_named]` 生成
pub struct NamedParts<'s> {
    pub inputs: &'s [ValueId],
    pub outputs: &'s [ValueId],
    /// 各操作数（`ins` 再 `outs`）的 indexing map；逐元素 op（定义里没有 maps）为 `None`，按操作数的秩取恒等或空
    pub maps: Option<Vec<AffineMap>>,
    pub region: RegionId,
    pub result_tensors: &'s [Ty],
}

impl NamedParts<'_> {
    /// `[affine_map<..>, ..]` 属性里的 maps
    pub fn maps_of(itn: &Interners, a: Attr) -> Option<Vec<AffineMap>> {
        Body::array(itn, a)?.iter().map(|&x| AffineMap::of(x, itn)).collect()
    }
}

/// 命名 op（matmul、conv、fill ..）：给出结构化部件
pub trait NamedStructured {
    fn parts(&self, ssa: &StaticSingleAssignment<'_>) -> NamedParts<'_>;
}

/// `[affine_map<..>, ..]` 是否等于缺省的 `defaults`（按结构比较）
pub fn is_default_maps(itn: &Interners, maps: Attr, defaults: &[AffineMap]) -> bool {
    NamedParts::maps_of(itn, maps).is_some_and(|m| m == defaults)
}

/// 缺省 maps 的属性：`[affine_map<..>, ..]`
pub fn maps_attr(itn: &Interners, defaults: &[AffineMap]) -> Attr {
    itn.attr(AttrData::Array(defaults.iter().map(|m| m.attr(itn)).collect()))
}

/// 缓存的 maps：符号代入 `syms` 后化简（没有符号的原样），结果不带符号
pub fn memo_maps(itn: &Interners, maps: &[AffineMap], syms: &[AffineExpr]) -> Attr {
    let bound = maps.iter().map(|m| {
        if m.syms == 0 {
            return m.attr(itn);
        }
        let results = m.results.iter().map(|r| r.replace(&[], syms).simplify(m.dims, 0)).collect();
        AffineMap { dims: m.dims, syms: 0, results }.attr(itn)
    });
    itn.attr(AttrData::Array(bound.collect()))
}

/// `dense<..>` 整数属性的第 `i` 个值（`dense<3>` 为每个都是 3）；没有属性时为 1（strides / dilations 的缺省值）
pub fn dense_at(itn: &Interners, a: Option<Attr>, i: usize) -> i64 {
    let Some(body) = a.and_then(|a| Body::builtin(itn, a, "dense")) else { return 1 };
    let inner = body.trim_start_matches('<').trim_end_matches('>').trim();
    let item = match inner.strip_prefix('[') {
        Some(list) => list.trim_end_matches(']').split(',').nth(i).unwrap_or("1"),
        None => inner,
    };
    item.trim().parse().unwrap_or(1)
}

/// 目标风格 op 的结果：`outs` 中张量类型的那些
pub fn tensor_results(ssa: &StaticSingleAssignment<'_>, outs: &[Ty]) -> Vec<Ty> {
    outs.iter().copied().filter(|&t| Shaped::tensor(t, ssa.cfg().interners()).is_some()).collect()
}

/// 短形式 `{ arith.addf {attrs} }` 能否表示函数体 `r`：只有一个块，块里恰是“payload op + linalg.yield 它的结果”，
/// payload 的 operand 依次是块参数（`init_first`：init 在前，如 reduce；否则只用输入，如 map）。能则返回 payload op。
pub fn short_payload(ssa: &StaticSingleAssignment<'_>, r: RegionId, init_first: bool) -> Option<OpId> {
    let [b] = ssa.region(r).blocks() else { return None };
    let ops: Vec<OpId> = ssa.block(*b).ops().collect();
    let [payload, y] = ops[..] else { return None };
    let args = ssa.block(*b).args();
    let operands = ssa.op(payload).data().operands();
    let fits = if init_first {
        // (init, in..)
        operands.len() == args.len() && operands.first() == args.last() && operands[1..].iter().zip(&args[..args.len() - 1]).all(|(o, a)| o == a)
    } else {
        // (in..)，init 不用
        !operands.is_empty() && operands.len() + 1 == args.len() && operands.iter().zip(args).all(|(o, a)| o == a)
    };
    let results = ssa.op(payload).data().results();
    let yields = ssa.op(y).is::<crate::dialects::linalg::Yield>() && results.len() == 1 && ssa.op(y).data().operands() == results;
    (fits && yields).then_some(payload)
}

/// ` { arith.addf {attrs} }`：payload 的属性中只省掉 `#arith.fastmath<none>`（同 MLIR 的 `printShortForm`；
/// `#arith.overflow<none>` 照写）
pub fn print_short(p: &Printer<'_>, ssa: &StaticSingleAssignment<'_>, payload: OpId) -> String {
    let (op, itn) = (ssa.op(payload).data(), ssa.cfg().interners());
    let mut all: Vec<(Sym, Attr)> = op.prop_list(itn).filter(|&(_, v)| Printer::attr_text(itn, v) != "#arith.fastmath<none>").map(|(n, v)| (itn.sym(n), v)).collect();
    all.extend(op.attrs());
    all.sort_by_key(|a| itn.sym_str(a.0));
    format!(" {{ {}{} }}", itn.sym_str(op.name()), p.attr_dict(itn, &all, &[]))
}

/// 短形式 `{ name {attrs} }`；没有时为 `None`
#[allow(clippy::type_complexity)]
pub fn parse_short(p: &mut Cursor<'_, '_>) -> Result<Option<(String, Vec<(Sym, Attr)>)>, ParseError> {
    if !p.eat("{") {
        return Ok(None);
    }
    let name = String::from(p.ident()?);
    let attrs = p.opt_dict()?;
    p.expect("}")?;
    Ok(Some((name, attrs)))
}

/// 长形式 `(%a: t, ..) { .. }`：入口块参数写在 region 之前
pub fn parse_long<'a>(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<RegionId, ParseError> {
    p.expect("(")?;
    let args = p.list(")", |p| {
        let name = p.value_name()?;
        p.expect(":")?;
        let ty = p.ty()?;
        Ok((name, ty, None))
    })?;
    p.region_with_entry(ctx, ssa, args)
}
