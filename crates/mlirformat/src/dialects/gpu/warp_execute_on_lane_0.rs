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
    pub warp_size: Attr,
    #[name = "warpRegion"]
    pub warp_region: RegionId,
    pub results: Vec<Ty>,
}

impl<'a> IRParse<'a> for WarpExecuteOnLane0Op {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = WarpExecuteOnLane0Op::default();
        p.expect("(")?;
        f.laneid = p.value(ssa)?;
        p.typed(ssa, f.laneid, Ty::INDEX);
        p.expect(")")?;
        p.expect("[")?;
        let size: i64 = p.number()?;
        p.expect("]")?;
        f.warp_size = Body::int_attr(ssa.cfg().interners(), size, Ty::I64);
        if p.eat_kw("args") {
            p.expect("(")?;
            f.args = p.values(ssa)?;
            p.expect(":")?;
            let args_ty: Vec<Ty> = p.types()?;
            p.expect(")")?;
            if f.args.len() != args_ty.len() {
                return p.err("as many types as args");
            }
            for (v, t) in f.args.iter().zip(&args_ty) {
                p.typed(ssa, *v, *t);
            }
        }
        if p.eat("->") {
            f.results = p.arrow_types()?;
        }
        f.warp_region = p.region(ctx, ssa)?;
        p.close_region(ssa, f.warp_region, "gpu.yield");
        f.attrs = p.opt_dict()?;
        Ok(f)
    }
}

impl IRPrint for WarpExecuteOnLane0Op {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let size = match itn.attr_data(self.warp_size) {
            AttrData::Int { .. } | AttrData::WideInt { .. } => Printer::attr_untyped(itn, self.warp_size),
            _ => Printer::attr_text(itn, self.warp_size),
        };
        let mut out = format!("({})[{size}]", p.value(self.laneid));
        if !self.args.is_empty() {
            out.push_str(&format!(" args({} : {})", p.values(&self.args), Printer::types_text(itn, self.args.iter().map(|v| ssa.value(*v).ty()))));
        }
        if !self.results.is_empty() {
            out.push_str(&format!(" -> ({})", Printer::types_text(itn, self.results.iter().copied())));
        }
        out.push(' ');
        if self.results.is_empty() {
            out.push_str(&p.region_eliding(ctx, ssa, self.warp_region, true, "gpu.yield"));
        } else {
            out.push_str(&p.region(ctx, ssa, self.warp_region, true));
        }
        out.push_str(&p.attr_dict(itn, &self.attrs, &[]));
        out
    }
}
