use super::*;

use mlircontext::Attr;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target attr-dict `:` custom<ContinuousTileSizeTypes>(type($target), type($tile_sizes), type($chunk_sizes))`
#[mlir::op(
    "transform.structured.continuous_tile_sizes",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), SameResultTypes(tile_sizes, chunk_sizes), ConfinedAttr<I64Attr, IntNonNegative>(dimension), ConfinedAttr<I64Attr, IntNonNegative>(target_size))
)]
pub struct ContinuousTileSizesOp {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub dimension: Attr,
    #[attr(int = "i64")]
    pub target_size: Attr,
    pub tile_sizes: Ty,
    pub chunk_sizes: Ty,
}

impl<'a> IRParse<'a> for ContinuousTileSizesOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new(p.interners(), "transform.structured.continuous_tile_sizes", false);
        let v = p.value(ssa)?;
        f.operand(v);
        f.read_dict(p)?;
        p.expect(":")?;
        let ft = p.fn_ty()?;
        let ([arg], [r]) = (&ft.0[..], &ft.1[..]) else { return p.err("expected a trailing functional type with one argument and one result") };
        p.typed(ssa, v, *arg);
        f.results(core::iter::repeat_n(*r, 2));
        f.finish(ssa, p)
    }
}

impl IRPrint for ContinuousTileSizesOp {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);

    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let s = self.to_op(itn);
        let d = syntax::dict::<Self>(p, itn, &s, &[], &[], false);
        format!(" {}{d} : ({}) -> {}", p.value(self.target), Printer::type_text(itn, ssa.value(self.target).ty()), Printer::type_text(itn, s.result_types()[0]))
    }
}

impl ContinuousTileSizesOp {
    fn result_names(&self, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}
