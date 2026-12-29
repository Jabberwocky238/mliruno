use super::*;

use mlircontext::{Attr, Dim, Context, ShapedKind, TypeData};

use super::common::{parse_position, position_attr, print_position};
use crate::Shaped;

/// `llvm.shufflevector %v1, %v2 [mask] attr-dict : v1-type`（结果是 mask 长度的同元素向量，`v1` 可伸缩则结果也可伸缩）。
/// 手写：上游格式里有 `custom<ShuffleType>`。
#[mlir::op(
    "llvm.shufflevector",
    traits(Pure, AllTypesMatch(v1, v2), DenseI32ArrayAttr(mask))
)]
pub struct ShuffleVectorOp {
    pub v1: ValueId,
    pub v2: ValueId,
    #[attr(dense = "i32")]
    pub mask: Attr,
    pub res: Ty,
}

impl<'a> IRParse<'a> for ShuffleVectorOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let v1 = p.value(ssa)?;
        p.expect(",")?;
        let v2 = p.value(ssa)?;
        let mask = parse_position(p)?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.ty()?;
        p.typed(ssa, v1, ty);
        p.typed(ssa, v2, ty);
        let res = shuffled(ssa.ctx(), ty, mask.len());
        Ok(ShuffleVectorOp { v1, v2, mask: position_attr(ssa.ctx(), &mask, 32), res, attrs })
    }
}

/// `n` 个 `ty` 元素的一维向量（MLIR 的 `getVectorType(elem, n, isScalable)`）
fn shuffled(ctx: &Context, ty: Ty, n: usize) -> Ty {
    let scalable = Shaped::of(ty, ctx).and_then(|s| s.shape).is_some_and(|d| d.iter().any(|d| matches!(d, Dim::Scalable(_))));
    let dim = if scalable { Dim::Scalable(n as i64) } else { Dim::Static(n as i64) };
    ctx.ty(TypeData::Shaped { kind: ShapedKind::Vector, shape: Some([dim].into()), elem: ctx.elem(ty), extras: [].into() })
}

impl IRPrint for ShuffleVectorOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        // 末尾的空格同 MLIR：custom<..> 什么也不打印，但前面照样留了空格
        alloc::format!(" {}, {} {}{} : {} ", p.value(self.v1), p.value(self.v2), print_position(ssa.ctx(), self.mask), p.attr_dict(ssa.ctx(), &self.attrs, &[]), Printer::type_text(ssa.ctx(), ssa.value(self.v1).ty()))
    }
}
