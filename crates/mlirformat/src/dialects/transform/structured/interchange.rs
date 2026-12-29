use super::*;

use mlircontext::Attr;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target (`iterator_interchange` `=` $iterator_interchange^)? attr-dict `:` custom<SemiFunctionType>(type($target), type($transformed), "false")`
#[mlir::op(
    "transform.structured.interchange",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed), Interchange(iterator_interchange), ConfinedAttr<DenseI64ArrayAttr, DenseArrayNonNegative>(iterator_interchange))
)]
pub struct InterchangeOp {
    pub target: ValueId,
    #[attr(dense = "i64")]
    pub iterator_interchange: Option<Attr>,
    pub transformed: Ty,
}

impl<'a> IRParse<'a> for InterchangeOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new(p.interners(), "transform.structured.interchange", false);
        let v = p.value(ssa)?;
        f.operand(v);
        if p.eat_kw("iterator_interchange") {
            p.expect("=")?;
            let a = syntax::read_ints(p, 64)?;
            f.attr("iterator_interchange", a);
        }
        f.read_dict(p)?;
        p.expect(":")?;
        let (arg, results) = syntax::read_semi(p, false)?;
        p.typed(ssa, v, arg);
        f.results(results);
        f.finish(ssa, p)
    }
}

impl IRPrint for InterchangeOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let s = self.to_op(itn);
        let ic = match self.iterator_interchange {
            Some(a) if !syntax::ints(itn, Some(a)).is_empty() => format!(" iterator_interchange = {}", syntax::show_ints(itn, a)),
            _ => String::new(),
        };
        let d = syntax::dict::<Self>(p, itn, &s, &["iterator_interchange"], &[], false);
        format!(" {}{ic}{d} : {}", p.value(self.target), syntax::show_semi(itn, ssa.value(self.target).ty(), &[self.transformed]))
    }
}
