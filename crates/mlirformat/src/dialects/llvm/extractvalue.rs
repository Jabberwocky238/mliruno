use super::*;

use super::common::{element_type, parse_position, position_attr, print_position};

/// `llvm.extractvalue %container[pos] attr-dict : container-type`（结果类型由聚合类型按位置推出）。
/// 手写：上游格式里有 `custom<InsertExtractValueElementType>`。
#[mlir::op(
    "llvm.extractvalue",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_AnyAggregate(container), LLVM_Type(res), ExtractValue(container, position, res), DenseI64ArrayAttr(position))
)]
pub struct ExtractValueOp {
    pub container: ValueId,
    #[attr(dense = "i64")]
    pub position: Attribute<'static>,
    pub res: Ty,
}

impl<'a> IRParse<'a> for ExtractValueOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let container = p.value(ssa)?;
        let pos = parse_position(p)?;
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let ty = p.ty()?.into_static();
        p.typed(ssa, container, ty.clone());
        let Some(res) = element_type(&ty, &pos) else { return p.err("invalid position for the aggregate type") };
        Ok(ExtractValueOp { container, position: position_attr(&pos, 64), res: ssa.interners().legacy_ty(&res), attrs })
    }
}

impl IRPrint for ExtractValueOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        // 末尾的空格同 MLIR：custom<..> 什么也不打印，但前面照样留了空格
        alloc::format!(" {}{}{} : {} ", p.value(self.container), print_position(&self.position), p.attr_dict(&self.attrs, &[]), ssa.value(self.container).ty())
    }
}
