use super::*;

use mlircontext::Attr;

use super::common::{parse_position, position_attr, print_position};
use crate::traits::LlvmTy;

/// `llvm.insertvalue %value, %container[pos] attr-dict : container-type`（值的类型由聚合类型按位置推出）。
/// 手写：上游格式里有 `custom<InsertExtractValueElementType>`。
#[mlir::op(
    "llvm.insertvalue",
    traits(Pure, AllTypesMatch(container, res), DenseI64ArrayAttr(position))
)]
pub struct InsertValueOp {
    pub container: ValueId,
    pub value: ValueId,
    #[attr(dense = "i64")]
    pub position: Attr,
    pub res: Ty,
}

impl<'a> IRParse<'a> for InsertValueOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let value = p.value(ssa)?;
        p.expect(",")?;
        let container = p.value(ssa)?;
        let pos = parse_position(p)?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.ty()?;
        let Some(elem) = LlvmTy::element_type(ssa.cfg().interners(), ty, &pos) else { return p.err("invalid position for the aggregate type") };
        p.typed(ssa, container, ty);
        p.typed(ssa, value, elem);
        Ok(InsertValueOp { container, value, position: position_attr(ssa.cfg().interners(), &pos, 64), res: ty, attrs })
    }
}

impl IRPrint for InsertValueOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        // 末尾的空格同 MLIR：custom<..> 什么也不打印，但前面照样留了空格
        alloc::format!(" {}, {}{}{} : {} ", p.value(self.value), p.value(self.container), print_position(ssa.cfg().interners(), self.position), p.attr_dict(ssa.cfg().interners(), &self.attrs, &[]), Printer::type_text(ssa.cfg().interners(), ssa.value(self.container).ty()))
    }
}
