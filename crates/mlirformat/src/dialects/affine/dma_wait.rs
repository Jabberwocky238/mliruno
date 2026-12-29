use super::*;

use mlircontext::Attr;

/// `affine.dma_wait %tag[%i], %num : memref<..>`：MLIR 的打印不写属性字典
#[mlir::op(
    "affine.dma_wait",
    traits(CustomMemAccess, DmaWait(operands, tag_map))
)]
pub struct DmaWaitOp {
    pub operands: Vec<ValueId>,
    pub tag_map: Attr,
}

impl<'a> IRParse<'a> for DmaWaitOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let tag = p.value(ssa)?;
        let (tag_map, idx) = read_access(p, ssa)?;
        p.expect(",")?;
        let num = p.value(ssa)?;
        p.expect(":")?;
        let tag_ty = p.ty()?;
        p.typed(ssa, tag, tag_ty);
        p.typed(ssa, num, Ty::INDEX);
        let mut op = DmaWaitOp { tag_map, ..Default::default() };
        op.operands.push(tag);
        op.operands.extend(idx);
        op.operands.push(num);
        Ok(op)
    }
}

impl IRPrint for DmaWaitOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let n = AffineMap::inputs_of(itn, self.tag_map);
        let vs = &self.operands;
        let (Some(tag), Some(idx), Some(num)) = (vs.first(), vs.get(1..1 + n), vs.get(1 + n)) else { return String::from(" <<invalid affine.dma_wait>>") };
        format!(" {}{}, {} : {}", p.value(*tag), show_access(p, itn, self.tag_map, idx), p.value(*num), Printer::type_text(itn, ssa.value(*tag).ty()))
    }
}

/// 读标签
impl crate::MemAccess for DmaWaitOp {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<Vec<crate::Access>> {
        Some(self.operands.first().map(|&t| crate::Access::read(t, crate::AccessSize::Whole)).into_iter().collect())
    }
}
