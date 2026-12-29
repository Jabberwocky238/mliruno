use super::*;

use mlircontext::{Attr, AttrData, Interners, TypeData};

use super::common::{take, with_props};

/// `llvm.alloca inalloca? %size x elem-type attr-dict : (size-type) -> res-type`。手写，照 MLIR `AllocaOp::parse` / `print`：
/// `alignment` 写在 attr-dict 里，为 0 时不写。
#[mlir::op(
    "llvm.alloca",
    traits(AllocatesScoped(res), I64Attr(alignment), TypeAttr(elem_type))
)]
pub struct AllocaOp {
    #[name = "arraySize"]
    pub array_size: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attr>,
    pub elem_type: Attr,
    pub inalloca: bool,
    pub res: Ty,
}

/// 整数属性是 0
fn is_zero(itn: &Interners, a: Attr) -> bool {
    itn.attr_data(a).as_i64() == Some(0)
}

impl<'a> IRParse<'a> for AllocaOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let inalloca = p.eat_kw("inalloca");
        let array_size = p.value(ssa)?;
        if !p.eat_kw("x") {
            return p.err("expected 'x'");
        }
        let elem = p.ty()?;
        let mut attrs = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.ty()?;
        let itn = ssa.cfg().interners().clone();
        let TypeData::Function { inputs, results } = itn.ty_data(ty) else { return p.err("expected trailing function type with one argument and one result") };
        let ([input], [res]) = (&**inputs, &**results) else { return p.err("expected trailing function type with one argument and one result") };
        p.typed(ssa, array_size, *input);
        let alignment = take(&itn, &mut attrs, "alignment").filter(|&a| !is_zero(&itn, a));
        Ok(AllocaOp { array_size, alignment, elem_type: itn.attr(AttrData::Type(elem)), inalloca, res: *res, attrs })
    }
}

impl IRPrint for AllocaOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let elem = Printer::attr_text(itn, self.elem_type);
        let dict = with_props(itn, &self.attrs, &[("alignment", self.alignment.filter(|&a| !is_zero(itn, a)))]);
        alloc::format!(
            "{} {} x {elem}{} : ({}) -> {}",
            if self.inalloca { " inalloca" } else { "" },
            p.value(self.array_size),
            p.attr_dict(itn, &dict, &[]),
            Printer::type_text(itn, ssa.value(self.array_size).ty()),
            Printer::type_text(itn, self.res)
        )
    }
}
