use super::*;

/// `gpu.warp_execute_on_lane_0(%laneid)[32] [args(%a, .. : t, ..)] [-> (t, ..)] { .. } {attrs}`
///
/// 没有结果时 region 末尾的 `gpu.yield` 是隐式的：打印时省略，读入时补上。
#[mlir::op(
    "gpu.warp_execute_on_lane_0",
    results(results),
    traits(HasRecursiveMemoryEffects, SingleBlock)
)]
pub struct WarpExecuteOnLane0Op {
    #[slot(laneid_ty)]
    pub laneid: ValueId,
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[attr(int = "i64")]
    pub warp_size: Attribute<'static>,
    #[region(name = "warpRegion")]
    pub warp_region: RegionId,
    #[dtype(is = index)]
    pub laneid_ty: Type<'static>,
    pub args_ty: Vec<Type<'static>>,
    pub results: Vec<Type<'static>>,
}

impl<'a> IRParse<'a> for WarpExecuteOnLane0Op {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = WarpExecuteOnLane0Op { laneid_ty: Type::Index, ..Default::default() };
        p.expect("(")?;
        f.laneid = p.value(ssa)?;
        p.typed(ssa, f.laneid, Type::Index);
        p.expect(")")?;
        p.expect("[")?;
        let size: i64 = p.number()?;
        p.expect("]")?;
        f.warp_size = Attribute::Int { lit: Str::from(format!("{size}")), ty: Some(Type::int(64)) };
        if p.eat_kw("args") {
            p.expect("(")?;
            f.args = p.values(ssa)?;
            p.expect(":")?;
            f.args_ty = p.types()?.into_iter().map(IntoStatic::into_static).collect();
            p.expect(")")?;
            if f.args.len() != f.args_ty.len() {
                return p.err("as many types as args");
            }
            for (v, t) in f.args.iter().zip(&f.args_ty) {
                p.typed(ssa, *v, t.clone());
            }
        }
        if p.eat("->") {
            f.results = p.arrow_types()?.into_iter().map(IntoStatic::into_static).collect();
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
            Attribute::Int { lit, .. } => String::from(&**lit),
            a => format!("{a}"),
        };
        let mut out = format!("({})[{size}]", p.value(self.laneid));
        if !self.args.is_empty() {
            let ts: Vec<Type<'_>> = self.args.iter().map(|v| ssa.value_type(*v).clone()).collect();
            out.push_str(&format!(" args({} : {})", p.values(&self.args), mlircontext::Type::join(&ts)));
        }
        if !self.results.is_empty() {
            out.push_str(&format!(" -> ({})", mlircontext::Type::join(&self.results)));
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
