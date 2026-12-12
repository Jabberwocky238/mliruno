use super::*;

use crate::dialects::memref::AtomicRMWKind;
use crate::Cases;

/// `affine.parallel (%i, ..) = (lb, ..) to (ub, ..) [step (s, ..)] [reduce ("addf", ..) -> (t, ..)] { .. } {attrs}`
///
/// 每一维的界是一个表达式或 `max(..)` / `min(..)`（几个表达式一组）；全部维的界合成一个映射，
/// 每组的表达式个数记在 `*BoundsGroups`。步长全为 1 时不写；没有结果时省略隐式的 `affine.yield`。
#[mlir::op(
    "affine.parallel",
    traits(AutomaticAllocationScope, HasRecursiveMemoryEffects, MemRefsNormalizable, RecursivelySpeculatableImplTrait, SingleBlock, SingleBlockImplicitTerminator)
)]
pub struct ParallelOp {
    pub reductions: Attribute<'static>,
    #[name = "lowerBoundsMap"]
    pub lower_bounds_map: Attribute<'static>,
    #[name = "lowerBoundsGroups"]
    pub lower_bounds_groups: Attribute<'static>,
    #[name = "upperBoundsMap"]
    pub upper_bounds_map: Attribute<'static>,
    #[name = "upperBoundsGroups"]
    pub upper_bounds_groups: Attribute<'static>,
    pub steps: Attribute<'static>,
    #[name = "mapOperands"]
    #[dtype(is = index)]
    pub map_operands: Vec<ValueId>,
    pub region: RegionId,
    pub results: Vec<Type<'static>>,
}

/// 每组的表达式个数写成 `dense<..> : tensor<Nxi32>`（MLIR 的 `getI32TensorAttr`）
fn groups_attr(groups: &[usize]) -> Attribute<'static> {
    let body = match groups {
        [] => String::from("<>"),
        [first, rest @ ..] if rest.iter().all(|g| g == first) => format!("<{first}>"),
        _ => format!("<[{}]>", groups.iter().map(|g| format!("{g}")).collect::<Vec<_>>().join(", ")),
    };
    let ty = Type::Shaped(Box::new(Shaped { kind: ShapedKind::Tensor, shape: Some(vec![Dim::Static(groups.len() as i64)]), elem: Box::new(Type::int(32)), extras: Vec::new() }));
    Attribute::Builtin { name: "dense".into(), body: body.into(), ty: Some(ty) }
}

/// [`groups_attr`] 的逆：每组的表达式个数
fn groups_of(a: &Attribute<'_>) -> Vec<usize> {
    let Attribute::Builtin { name, body, ty: Some(t) } = a else { return Vec::new() };
    let n = t.shape().and_then(|s| s.first()).map_or(0, |d| if let Dim::Static(k) = d { *k as usize } else { 0 });
    let inner = body.trim().trim_start_matches('<').trim_end_matches('>').trim();
    if &**name != "dense" || inner.is_empty() {
        return Vec::new();
    }
    match inner.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
        Some(list) => list.split(',').filter_map(|x| x.trim().parse().ok()).collect(),
        None => vec![inner.parse().unwrap_or(1); n],
    }
}

/// 整数数组属性 `[1, 2]`（不带类型）
fn ints(xs: &[i64]) -> Attribute<'static> {
    Attribute::Array(xs.iter().map(|x| Attribute::Int { lit: format!("{x}").into(), ty: None }).collect())
}

fn ints_of(a: &Attribute<'_>) -> Vec<i64> {
    match a {
        Attribute::Array(xs) => xs.iter().filter_map(|x| if let Attribute::Int { lit, .. } = x { lit.trim().parse().ok() } else { None }).collect(),
        _ => Vec::new(),
    }
}

/// 一边的界：各组的表达式，多于一个时写成 `kw(..)`（MLIR 的 `printMinMaxBound`）
fn show_bounds(p: &Printer<'_>, map: &Attribute<'static>, groups: &Attribute<'static>, operands: &[ValueId], kw: &str) -> String {
    let m = map_of(map);
    let mut exprs = m.results.iter().map(|e| show_expr(p, e, m.dims, operands));
    let parts: Vec<String> = groups_of(groups)
        .into_iter()
        .map(|n| {
            let these: Vec<String> = exprs.by_ref().take(n).collect();
            if n == 1 { these.concat() } else { format!("{kw}({})", these.join(", ")) }
        })
        .collect();
    parts.join(", ")
}

impl ParallelOp {
    /// 各维的步长
    pub fn step_values(&self) -> Vec<i64> {
        ints_of(&self.steps)
    }

    /// 设各维的步长
    pub fn set_steps(&mut self, steps: &[i64]) {
        self.steps = ints(steps);
    }

    /// 下界每组（每维）的表达式个数
    pub fn lower_groups(&self) -> Vec<usize> {
        groups_of(&self.lower_bounds_groups)
    }

    /// 上界每组（每维）的表达式个数
    pub fn upper_groups(&self) -> Vec<usize> {
        groups_of(&self.upper_bounds_groups)
    }

    /// 设下界每组的表达式个数
    pub fn set_lower_groups(&mut self, groups: &[usize]) {
        self.lower_bounds_groups = groups_attr(groups);
    }

    /// 设上界每组的表达式个数
    pub fn set_upper_groups(&mut self, groups: &[usize]) {
        self.upper_bounds_groups = groups_attr(groups);
    }
}

impl<'a> IRParse<'a> for ParallelOp {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = ParallelOp ::default();
        p.expect("(")?;
        let ivs = p.list(")", |p| p.value_name())?;
        p.expect("=")?;
        p.expect("(")?;
        let (lb, lb_operands, lb_groups) = read_grouped(p, ssa, "max")?;
        p.expect_lit("to")?;
        p.expect("(")?;
        let (ub, ub_operands, ub_groups) = read_grouped(p, ssa, "min")?;
        op.lower_bounds_map = Attribute::from(&lb);
        op.lower_bounds_groups = groups_attr(&lb_groups);
        op.upper_bounds_map = Attribute::from(&ub);
        op.upper_bounds_groups = groups_attr(&ub_groups);
        op.map_operands = lb_operands;
        op.map_operands.extend(ub_operands);
        let steps = if p.eat_kw("step") {
            p.expect("(")?;
            let (m, _) = read_exprs(p, ssa, ")")?;
            match m.results.iter().map(AffineExpr::as_const).collect::<Option<Vec<i64>>>() {
                Some(s) => s,
                None => return p.err("steps must be constant integers"),
            }
        } else {
            vec![1; ivs.len()]
        };
        op.steps = ints(&steps);
        let mut kinds = Vec::new();
        if p.eat_kw("reduce") {
            p.expect("(")?;
            kinds = p.list(")", |p| {
                p.ws();
                let w = p.string()?;
                match AtomicRMWKind::from_word(w) {
                    Some(k) => Ok(k.index()),
                    None => p.err(format!("invalid reduction value: \"{w}\"")),
                }
            })?;
        }
        op.reductions = ints(&kinds);
        if p.eat("->") {
            op.results = p.arrow_types()?.into_iter().map(IntoStatic::into_static).collect();
        }
        let args = ivs.into_iter().map(|n| (n, Type::Index, None)).collect();
        op.region = p.region_with_entry(ctx, ssa, args)?;
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.close_region(ssa, op.region, "affine.yield");
        Ok(op)
    }
}

impl IRPrint for ParallelOp {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let ivs = ssa.region(self.region).blocks().first().map(|b| ssa.block(*b).args().to_vec()).unwrap_or_default();
        let lb_inputs = inputs(&self.lower_bounds_map).min(self.map_operands.len());
        let (lb_ops, ub_ops) = self.map_operands.split_at(lb_inputs);
        let lb = show_bounds(p, &self.lower_bounds_map, &self.lower_bounds_groups, lb_ops, "max");
        let ub = show_bounds(p, &self.upper_bounds_map, &self.upper_bounds_groups, ub_ops, "min");
        let mut out = format!(" ({}) = ({lb}) to ({ub})", p.values(&ivs));
        let steps = ints_of(&self.steps);
        if !steps.iter().all(|s| *s == 1) {
            out.push_str(&format!(" step ({})", steps.iter().map(|s| format!("{s}")).collect::<Vec<_>>().join(", ")));
        }
        if !self.results.is_empty() {
            let kinds: Vec<String> = ints_of(&self.reductions).into_iter().map(|k| format!("\"{}\"", AtomicRMWKind::from_index(k).map_or("", |k| k.word()))).collect();
            out.push_str(&format!(" reduce ({}) -> ({})", kinds.join(", "), mlircontext::Type::join(&self.results)));
        }
        out.push(' ');
        if self.results.is_empty() {
            out.push_str(&p.region_eliding(ctx, ssa, self.region, false, "affine.yield"));
        } else {
            out.push_str(&p.region(ctx, ssa, self.region, false));
        }
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out
    }
}
