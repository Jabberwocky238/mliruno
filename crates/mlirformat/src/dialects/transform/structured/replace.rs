use super::*;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target attr-dict-with-keyword regions `:` custom<SemiFunctionType>(type($target), type($replacement), "false")`
#[mlir::op(
    "transform.structured.replace",
    traits(TransformOpInterface, HasOnlyGraphRegion, IsIsolatedFromAbove, NoTerminator, SingleBlock)
)]
pub struct ReplaceOp {
    pub target: ValueId,
    pub body_region: RegionId,
    pub replacement: Ty,
}

impl<'a> IRParse<'a> for ReplaceOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new(p.interners(), "transform.structured.replace", false);
        let v = p.value(ssa)?;
        f.operand(v);
        let a = p.opt_attributes()?;
        f.attrs(a);
        let r = p.region(ctx, ssa)?;
        f.region(r);
        p.expect(":")?;
        let (arg, results) = syntax::read_semi(p, false)?;
        p.typed(ssa, v, arg);
        f.results(results);
        f.finish(ssa, p)
    }
}

impl IRPrint for ReplaceOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let s = self.to_op(itn);
        let d = syntax::dict::<Self>(p, itn, &s, &[], &[], true);
        format!(" {}{d} {} : {}", p.value(self.target), p.region(ctx, ssa, self.body_region, true), syntax::show_semi(itn, ssa.value(self.target).ty(), &[self.replacement]))
    }
}
