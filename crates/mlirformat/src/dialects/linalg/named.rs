//! 命名 op 共用的 custom 形式（MLIR 的 `parseNamedStructuredOp` / `printNamedStructuredOp`）：
//! `[indexing_maps = [..]] {attrs} ins(%a, .. : t, ..) outs(%c, .. : t, ..) [-> t / (t, ..)]`。

use mlircontext::{AffineMap, Attribute, IntoStatic, NamedAttr, Type, ValueId};

use crate::{join_types, Cursor, ParseError, Printer, SsaCfg};

/// 读到的命名 op 的各部分
pub struct Named {
    /// `indexing_maps = [..]`（没写时为 `None`）
    pub maps: Option<Attribute<'static>>,
    pub inputs: Vec<ValueId>,
    pub inputs_ty: Vec<Type<'static>>,
    pub outputs: Vec<ValueId>,
    pub outputs_ty: Vec<Type<'static>>,
    pub attrs: Vec<NamedAttr<'static>>,
    pub results: Vec<Type<'static>>,
}

impl Named {
    /// 取出属性 `name`（命名 op 自己的 property，如 `cast`）
    pub fn take(&mut self, name: &str) -> Option<Attribute<'static>> {
        let at = self.attrs.iter().position(|a| &*a.name == name)?;
        self.attrs.remove(at).value
    }

    /// 全部操作数类型（`ins` 再 `outs`）
    pub fn operand_types(&self) -> Vec<Type<'static>> {
        self.inputs_ty.iter().chain(&self.outputs_ty).cloned().collect()
    }
}

/// `ins(%a, %b : t, u)` / `outs(..)` 的括号部分
fn operands<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>) -> Result<(Vec<ValueId>, Vec<Type<'static>>), ParseError> {
    p.expect("(")?;
    if p.eat(")") {
        return Ok((Vec::new(), Vec::new()));
    }
    let values = p.values(ssa)?;
    p.expect(":")?;
    let types: Vec<Type<'static>> = p.types()?.into_iter().map(IntoStatic::into_static).collect();
    p.expect(")")?;
    if values.len() != types.len() {
        return p.err("as many types as operands");
    }
    for (v, t) in values.iter().zip(&types) {
        p.typed(ssa, *v, t.clone());
    }
    Ok((values, types))
}

/// 只读 `ins(..) outs(..)`（后面紧跟函数体 region 的 op 用，如 `linalg.generic`）
#[allow(clippy::type_complexity)]
pub fn parse_ins_outs<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>) -> Result<(Vec<ValueId>, Vec<Type<'static>>, Vec<ValueId>, Vec<Type<'static>>), ParseError> {
    let (inputs, inputs_ty) = if p.eat_kw("ins") { operands(p, ssa)? } else { (Vec::new(), Vec::new()) };
    let (outputs, outputs_ty) = if p.eat_kw("outs") { operands(p, ssa)? } else { (Vec::new(), Vec::new()) };
    Ok((inputs, inputs_ty, outputs, outputs_ty))
}

pub fn parse<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>) -> Result<Named, ParseError> {
    let maps = if p.eat_kw("indexing_maps") {
        p.expect("=")?;
        Some(p.attr()?.into_static())
    } else {
        None
    };
    let mut attrs: Vec<NamedAttr<'static>> = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
    let (inputs, inputs_ty, outputs, outputs_ty) = parse_ins_outs(p, ssa)?;
    attrs.extend(p.opt_dict()?.into_iter().map(IntoStatic::into_static));
    let results = if p.eat("->") { p.arrow_types()?.into_iter().map(IntoStatic::into_static).collect() } else { Vec::new() };
    Ok(Named { maps, inputs, inputs_ty, outputs, outputs_ty, attrs, results })
}

/// ` ins(%a, %b : t, u)`；没有操作数时为空串
fn print_operands(p: &Printer<'_>, ssa: &SsaCfg<'_>, kw: &str, vs: &[ValueId]) -> String {
    if vs.is_empty() {
        return String::new();
    }
    let ts: Vec<Type<'_>> = vs.iter().map(|v| ssa.value_type(*v).clone()).collect();
    format!(" {kw}({} : {})", p.values(vs), join_types(&ts))
}

/// 打印：`maps` 只在与缺省值不同时写出；`props` 是命名 op 自己写进 attr-dict 的 property（如 `cast`）
pub fn print(p: &Printer<'_>, ssa: &SsaCfg<'_>, maps: Option<&Attribute<'static>>, props: &[NamedAttr<'static>], attrs: &[NamedAttr<'static>], inputs: &[ValueId], outputs: &[ValueId], results: &[Type<'static>]) -> String {
    let mut out = String::new();
    if let Some(m) = maps {
        out.push_str(&format!(" indexing_maps = {m}"));
    }
    // 校验时缓存的 maps 不打印（同 MLIR）
    let mut all: Vec<NamedAttr<'static>> = props.iter().chain(attrs).filter(|a| &*a.name != "linalg.memoized_indexing_maps").cloned().collect();
    all.sort_by(|a, b| a.name.cmp(&b.name));
    out.push_str(&p.attr_dict(&all, &[]));
    out.push_str(&print_operands(p, ssa, "ins", inputs));
    out.push_str(&print_operands(p, ssa, "outs", outputs));
    match results {
        [] => {}
        [t] => out.push_str(&format!(" -> {t}")),
        ts => out.push_str(&format!(" -> ({})", join_types(ts))),
    }
    out
}

/// `[affine_map<..>, ..]` 是否等于缺省的 `defaults`（按结构比较）
pub fn is_default_maps(maps: &Attribute<'_>, defaults: &[AffineMap]) -> bool {
    match maps {
        Attribute::Array(xs) => xs.len() == defaults.len() && xs.iter().zip(defaults).all(|(x, d)| AffineMap::try_from(x).as_ref() == Ok(d)),
        _ => false,
    }
}

/// 缺省 maps 的属性：`[affine_map<..>, ..]`
pub fn maps_attr(defaults: &[AffineMap]) -> Attribute<'static> {
    Attribute::Array(defaults.iter().map(Attribute::from).collect())
}

/// 目标风格 op 的结果：`outs` 中张量类型的那些
pub fn tensor_results(outs: &[Type<'static>]) -> Vec<Type<'static>> {
    outs.iter().filter(|t| matches!(t, Type::Shaped(s) if s.kind == mlircontext::ShapedKind::Tensor)).cloned().collect()
}
