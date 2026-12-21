use super::*;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target attr-dict `:` custom<ContinuousTileSizeTypes>(type($target), type($tile_sizes), type($chunk_sizes))`
#[mlir::op(
    "transform.structured.continuous_tile_sizes",
    traits(TransformOpInterface, ReportTrackingListenerFailuresOpTrait, TransformHandleTypeInterface(target), SameResultTypes(tile_sizes, chunk_sizes), ConfinedAttr<I64Attr, IntNonNegative>(dimension), ConfinedAttr<I64Attr, IntNonNegative>(target_size))
)]
pub struct ContinuousTileSizesOp {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub dimension: Attribute<'static>,
    #[attr(int = "i64")]
    pub target_size: Attribute<'static>,
    pub tile_sizes: Ty,
    pub chunk_sizes: Ty,
}

impl<'a> IRParse<'a> for ContinuousTileSizesOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new("transform.structured.continuous_tile_sizes", false);
        let v = p.value(ssa)?;
        f.operand(v);
        f.read_dict(p)?;
        p.expect(":")?;
        let ft = p.fn_ty()?;
        let ([arg], [r]) = (&ft.inputs[..], &ft.results[..]) else { return p.err("expected a trailing functional type with one argument and one result") };
        p.typed(ssa, v, arg.clone());
        f.results(core::iter::repeat_n(r.clone(), 2));
        f.finish(ssa, p)
    }
}

impl IRPrint for ContinuousTileSizesOp {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);

    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state(ssa.interners());
        let d = syntax::dict(p, ssa.interners(), &s, &[], &[], false);
        let r: Vec<_> = s.results.iter().map(|&x| ssa.interners().legacy_type(x).clone()).collect();
        format!(" {}{d} : ({}) -> {}", p.value(self.target), ssa.value(self.target).ty(), r[0])
    }
}

impl ContinuousTileSizesOp {
    fn result_names(&self, ssa: &SsaCfg<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}
