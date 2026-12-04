#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.warp_execute_on_lane_0(%id)[32] args(%a : t) -> (types) { ^bb0(..): .. } {attrs}`: the
/// terminator left out where nothing is yielded
#[mlir::op("gpu.warp_execute_on_lane_0", custom, results(results), traits(HasRecursiveMemoryEffects, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::gpu::YieldOp), ods("warp_size" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }))]
pub struct WarpExecuteOnLane0Op<'a> {
    #[slot(laneid_ty)]
    pub laneid: ValueId,
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[attr(int = "i64")]
    pub warp_size: Attribute<'a>,
    #[region(name = "warpRegion")]
    pub warp_region: RegionId,
    #[dtype(is = index)]
    pub laneid_ty: Type<'a>,
    pub args_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

impl Print for WarpExecuteOnLane0Op<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Attribute::Int { lit, .. } = &self.warp_size else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_char('(')?;
        p.value(self.laneid)?;
        write!(p, ")[{lit}]")?;
        if !self.args.is_empty() {
            p.write_str(" args(")?;
            p.values(&self.args, ", ")?;
            write!(p, " : {})", crate::print::Sep(&self.args_ty, ", "))?;
        }
        if !self.results.is_empty() {
            write!(p, " -> ({})", crate::print::Sep(&self.results, ", "))?;
        }
        p.write_char(' ')?;
        if self.results.is_empty() {
            p.region_body_with_args(self.warp_region, "gpu.yield")?;
        } else {
            p.region(self.warp_region, true)?;
        }
        p.attr_dict("", &self.attrs, &["warp_size"])?;
        p.loc(&self.loc)
    }
}

impl Parse for WarpExecuteOnLane0Op<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        p.expect("(")?;
        let laneid = p.value()?;
        p.expect(")")?;
        p.expect("[")?;
        let size: i64 = p.number()?;
        p.expect("]")?;
        let (mut args, mut args_ty) = (Vec::new(), Vec::new());
        if p.eat_kw("args") {
            p.expect("(")?;
            args = crate::dialects::hand::values(p)?;
            p.expect(":")?;
            args_ty = crate::dialects::hand::types(p)?;
            p.expect(")")?;
        }
        if args.len() != args_ty.len() {
            return p.err("as many types as args");
        }
        let results = if p.eat("->") { p.results_ty()? } else { Vec::new() };
        let warp_region = p.region()?;
        p.close_region(warp_region, "gpu.yield");
        let warp_size = Attribute::of_int(size.into(), Type::int(64));
        let op = WarpExecuteOnLane0Op { laneid, args, warp_size, warp_region, laneid_ty: Type::Index, args_ty, results, attrs: p.opt_dict()?, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
