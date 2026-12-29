use super::*;

use mlircontext::Attr;

/// `llvm.intr.ubsantrap <{failureKind = k : i8}> attr-dict`（上游 `prop-dict attr-dict`，宏还不支持 `prop-dict`，手写）
#[mlir::op(
    "llvm.intr.ubsantrap",
    traits(I8Attr(failure_kind))
)]
pub struct UBSanTrap {
    #[name = "failureKind"]
    #[attr(int = "i8")]
    pub failure_kind: Attr,
}

impl<'a> IRParse<'a> for UBSanTrap {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let props = p.opt_dict()?;
        p.expect(">")?;
        let mut op = UBSanTrap::default();
        if let Err(e) = op.__absorb_attrs(ssa.cfg().interners(), props) {
            return p.err(e);
        }
        if !op.attrs.is_empty() {
            return p.err("unknown property in prop-dict");
        }
        op.attrs = p.opt_dict()?;
        Ok(op)
    }
}

impl IRPrint for UBSanTrap {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        alloc::format!(" <{{failureKind = {}}}>{}", Printer::attr_text(ssa.cfg().interners(), self.failure_kind), p.attr_dict(ssa.cfg().interners(), &self.attrs, &[]))
    }
}
