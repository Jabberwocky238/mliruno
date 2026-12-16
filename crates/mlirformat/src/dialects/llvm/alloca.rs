use super::*;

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
    pub alignment: Option<Attribute<'static>>,
    pub elem_type: Attribute<'static>,
    pub inalloca: bool,
    pub res: Ty,
}

/// 整数属性是 0
fn is_zero(a: &Attribute<'_>) -> bool {
    matches!(a, Attribute::Int { .. }) && a.as_i64() == Some(0)
}

impl<'a> IRParse<'a> for AllocaOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let inalloca = p.eat_kw("inalloca");
        let array_size = p.value(ssa)?;
        if !p.eat_kw("x") {
            return p.err("expected 'x'");
        }
        let elem = p.ty()?.into_static();
        let mut attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let Type::Function(f) = p.ty()?.into_static() else { return p.err("expected trailing function type with one argument and one result") };
        let ([input], [res]) = (&*f.inputs, &*f.results) else { return p.err("expected trailing function type with one argument and one result") };
        p.typed(ssa, array_size, input.clone());
        let alignment = take(&mut attrs, "alignment").filter(|a| !is_zero(a));
        Ok(AllocaOp { array_size, alignment, elem_type: Attribute::Type(elem), inalloca, res: ssa.interners().legacy_ty(res), attrs })
    }
}

impl IRPrint for AllocaOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let elem = match &self.elem_type {
            Attribute::Type(t) => alloc::format!("{t}"),
            a => alloc::format!("{a}"),
        };
        let dict = with_props(&self.attrs, &[("alignment", self.alignment.clone().filter(|a| !is_zero(a)))]);
        alloc::format!(
            "{} {} x {elem}{} : ({}) -> {}",
            if self.inalloca { " inalloca" } else { "" },
            p.value(self.array_size),
            p.attr_dict(&dict, &[]),
            ssa.value(self.array_size).ty(),
            ssa.interners().legacy_type(self.res)
        )
    }
}
