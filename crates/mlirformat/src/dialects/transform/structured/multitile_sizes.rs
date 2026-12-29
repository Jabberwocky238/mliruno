use super::*;

use mlircontext::Attr;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target attr-dict `:` custom<MultitileSizesTypes>(type($target), type($low_size), type($high_size), type($split_point))`
#[mlir::op(
    "transform.structured.multitile_sizes",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), MultiTileSizes(low_size, high_size, split_point), I64Attr(dimension), I64Attr(target_size), I64Attr(divisor))
)]
pub struct MultiTileSizesOp {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub dimension: Attr,
    #[attr(int = "i64")]
    pub target_size: Attr,
    #[attr(int = "i64", default = "1")]
    pub divisor: Option<Attr>,
    pub low_size: Ty,
    pub high_size: Ty,
    pub split_point: Ty,
}

impl<'a> IRParse<'a> for MultiTileSizesOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new(p.interners(), "transform.structured.multitile_sizes", false);
        let v = p.value(ssa)?;
        f.operand(v);
        f.read_dict(p)?;
        p.expect(":")?;
        let ft = p.fn_ty()?;
        let ([arg], [r]) = (&ft.0[..], &ft.1[..]) else { return p.err("expected a trailing functional type with one argument and one result") };
        p.typed(ssa, v, *arg);
        f.results(core::iter::repeat_n(*r, 3));
        f.finish(ssa, p)
    }
}

impl IRPrint for MultiTileSizesOp {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);

    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let s = self.to_op(itn);
        let d = syntax::dict::<Self>(p, itn, &s, &[], &[("divisor", "1 : i64")], false);
        format!(" {}{d} : ({}) -> {}", p.value(self.target), Printer::type_text(itn, ssa.value(self.target).ty()), Printer::type_text(itn, s.result_types()[0]))
    }
}

impl MultiTileSizesOp {
    fn result_names(&self, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}
