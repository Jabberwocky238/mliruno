use super::*;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target attr-dict `:` custom<MultitileSizesTypes>(type($target), type($low_size), type($high_size), type($split_point))`
#[mlir::op(
    "transform.structured.multitile_sizes",
    traits(TransformOpInterface, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), MultiTileSizes(low_size, high_size, split_point), I64Attr(dimension), I64Attr(target_size), I64Attr(divisor))
)]
pub struct MultiTileSizesOp {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub dimension: Attribute<'static>,
    #[attr(int = "i64")]
    pub target_size: Attribute<'static>,
    #[attr(int = "i64", default = "1")]
    pub divisor: Option<Attribute<'static>>,
    pub low_size: Ty,
    pub high_size: Ty,
    pub split_point: Ty,
}

impl<'a> IRParse<'a> for MultiTileSizesOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new("transform.structured.multitile_sizes", false);
        let v = p.value(ssa)?;
        f.operand(v);
        f.read_dict(p)?;
        p.expect(":")?;
        let ft = p.fn_ty()?;
        let ([arg], [r]) = (&ft.inputs[..], &ft.results[..]) else { return p.err("expected a trailing functional type with one argument and one result") };
        p.typed(ssa, v, arg.clone());
        f.results(core::iter::repeat_n(r.clone(), 3));
        f.finish(ssa, p)
    }
}

impl IRPrint for MultiTileSizesOp {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);

    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state(ssa.interners());
        let d = syntax::dict(p, ssa.interners(), &s, &[], &[("divisor", "1 : i64")], false);
        let r: Vec<_> = s.results.iter().map(|&x| ssa.interners().legacy_type(x).clone()).collect();
        format!(" {}{d} : ({}) -> {}", p.value(self.target), ssa.value(self.target).ty(), r[0])
    }
}

impl MultiTileSizesOp {
    fn result_names(&self, ssa: &SsaCfg<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}
