use super::*;

/// `gpu.warp_execute_on_lane_0(%laneid)[32] [args(%a, .. : t, ..)] [-> (t, ..)] { .. } {attrs}`
///
/// 没有结果时 region 末尾的 `gpu.yield` 是隐式的：打印时省略，读入时补上。
#[mlir::op(
    "gpu.warp_execute_on_lane_0",
    traits(HasRecursiveMemoryEffects, SingleBlock)
)]
pub struct WarpExecuteOnLane0Op {
    #[dtype(is = index)]
    pub laneid: ValueId,
    pub args: Vec<ValueId>,
    #[attr(int = "i64")]
    pub warp_size: Attribute<'static>,
    #[name = "warpRegion"]
    pub warp_region: RegionId,
    pub results: Vec<Ty>,
}

impl<'a> IRParse<'a> for WarpExecuteOnLane0Op {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = WarpExecuteOnLane0Op::default();
        p.expect("(")?;
        f.laneid = p.value(ssa)?;
        p.typed(ssa, f.laneid, Type::Index);
        p.expect(")")?;
        p.expect("[")?;
        let size: i64 = p.number()?;
        p.expect("]")?;
        f.warp_size = Attribute::of_int(size as i128, Type::int(64));
        if p.eat_kw("args") {
            p.expect("(")?;
            f.args = p.values(ssa)?;
            p.expect(":")?;
            let args_ty: Vec<Type<'static>> = p.types()?.into_iter().map(IntoStatic::into_static).collect();
            p.expect(")")?;
            if f.args.len() != args_ty.len() {
                return p.err("as many types as args");
            }
            for (v, t) in f.args.iter().zip(&args_ty) {
                p.typed(ssa, *v, t.clone());
            }
        }
        if p.eat("->") {
            f.results = p.arrow_types()?.iter().map(|t| ssa.interners().legacy_ty(t)).collect();
        }
        f.warp_region = p.region(ctx, ssa)?;
        p.close_region(ssa, f.warp_region, "gpu.yield");
        f.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(f)
    }
}

impl IRPrint for WarpExecuteOnLane0Op {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let size = match &self.warp_size {
            a @ Attribute::Int { .. } => format!("{}", a.clone().untyped()),
            a => format!("{a}"),
        };
        let mut out = format!("({})[{size}]", p.value(self.laneid));
        if !self.args.is_empty() {
            let ts: Vec<Type<'_>> = self.args.iter().map(|v| ssa.value(*v).ty().clone()).collect();
            out.push_str(&format!(" args({} : {})", p.values(&self.args), mlircontext::Type::join(&ts)));
        }
        if !self.results.is_empty() {
            out.push_str(&format!(" -> ({})", mlircontext::Type::join(&self.results.iter().map(|&t| ssa.interners().legacy_type(t).clone()).collect::<Vec<_>>())));
        }
        out.push(' ');
        if self.results.is_empty() {
            out.push_str(&p.region_eliding(ctx, ssa, self.warp_region, true, "gpu.yield"));
        } else {
            out.push_str(&p.region(ctx, ssa, self.warp_region, true));
        }
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out
    }
}
