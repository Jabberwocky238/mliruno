use super::*;

use mlircontext::Attr;

use super::common::{parse_bundles, print_bundles};

/// `llvm.intr.assume %cond ["tag"(..), ..]? : i1 attr-dict`。手写：上游格式里有 `custom<OpBundles>`。
#[mlir::op(
    "llvm.intr.assume",
    traits(I1(cond), LLVM_Type(op_bundle_operands), OperandBundles(op_bundle_sizes, op_bundle_tags), DenseI32ArrayAttr(op_bundle_sizes), ArrayAttr(op_bundle_tags))
)]
pub struct AssumeOp {
    #[dtype(is = i1)]
    pub cond: ValueId,
    pub op_bundle_operands: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub op_bundle_sizes: Attr,
    pub op_bundle_tags: Option<Attr>,
}

impl<'a> IRParse<'a> for AssumeOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let cond = p.value(ssa)?;
        let bundles = parse_bundles(p, ssa)?;
        p.expect(":")?;
        let t = p.ty()?;
        p.typed(ssa, cond, t);
        let attrs = p.opt_dict()?;
        Ok(AssumeOp { cond, op_bundle_operands: bundles.operands, op_bundle_sizes: bundles.sizes, op_bundle_tags: bundles.tags, attrs })
    }
}

impl IRPrint for AssumeOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        alloc::format!(
            " {}{} : {}{}",
            p.value(self.cond),
            print_bundles(p, ssa, &self.op_bundle_operands, self.op_bundle_sizes, self.op_bundle_tags),
            Printer::type_text(ssa.cfg().interners(), ssa.value(self.cond).ty()),
            p.attr_dict(ssa.cfg().interners(), &self.attrs, &[])
        )
    }
}
