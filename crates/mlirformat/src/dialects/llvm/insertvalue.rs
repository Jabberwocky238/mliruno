use super::*;

use super::common::{element_type, parse_position, position_attr, print_position};

/// `llvm.insertvalue %value, %container[pos] attr-dict : container-type`（值的类型由聚合类型按位置推出）。
/// 手写：上游格式里有 `custom<InsertExtractValueElementType>`。
#[mlir::op(
    "llvm.insertvalue",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, AllTypesMatch(container, res), NoMemoryEffect, DenseI64ArrayAttr(position))
)]
pub struct InsertValueOp {
    pub container: ValueId,
    pub value: ValueId,
    #[attr(dense = "i64")]
    pub position: Attribute<'static>,
    pub res: Ty,
}

impl<'a> IRParse<'a> for InsertValueOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let value = p.value(ssa)?;
        p.expect(",")?;
        let container = p.value(ssa)?;
        let pos = parse_position(p)?;
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let ty = p.ty()?.into_static();
        let Some(elem) = element_type(&ty, &pos) else { return p.err("invalid position for the aggregate type") };
        p.typed(ssa, container, ty.clone());
        p.typed(ssa, value, elem);
        Ok(InsertValueOp { container, value, position: position_attr(&pos, 64), res: ssa.interners().legacy_ty(&ty), attrs })
    }
}

impl IRPrint for InsertValueOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        // 末尾的空格同 MLIR：custom<..> 什么也不打印，但前面照样留了空格
        alloc::format!(" {}, {}{}{} : {} ", p.value(self.value), p.value(self.container), print_position(&self.position), p.attr_dict(&self.attrs, &[]), ssa.value(self.container).ty())
    }
}
