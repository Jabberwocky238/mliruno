use super::*;

use super::common::{parse_position, position_attr, print_position};

/// `llvm.shufflevector %v1, %v2 [mask] attr-dict : v1-type`（结果是 mask 长度的同元素向量，`v1` 可伸缩则结果也可伸缩）。
/// 手写：上游格式里有 `custom<ShuffleType>`。
#[mlir::op(
    "llvm.shufflevector",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, AllTypesMatch(v1, v2), NoMemoryEffect, DenseI32ArrayAttr(mask))
)]
pub struct ShuffleVectorOp {
    pub v1: ValueId,
    pub v2: ValueId,
    #[attr(dense = "i32")]
    pub mask: Attribute<'static>,
    pub res: Ty,
}

impl<'a> IRParse<'a> for ShuffleVectorOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let v1 = p.value(ssa)?;
        p.expect(",")?;
        let v2 = p.value(ssa)?;
        let mask = parse_position(p)?;
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let ty = p.ty()?.into_static();
        p.typed(ssa, v1, ty.clone());
        p.typed(ssa, v2, ty.clone());
        let res = shuffled(&ty, mask.len());
        Ok(ShuffleVectorOp { v1, v2, mask: position_attr(&mask, 32), res: ssa.interners().legacy_ty(&res), attrs })
    }
}

/// `n` 个 `ty` 元素的一维向量（MLIR 的 `getVectorType(elem, n, isScalable)`）
fn shuffled(ty: &Type<'static>, n: usize) -> Type<'static> {
    let scalable = ty.shape().is_some_and(|d| d.iter().any(|d| matches!(d, mlircontext::Dim::Scalable(_))));
    Type::vector(&[n as i64], &[scalable], ty.element_type().clone())
}

impl IRPrint for ShuffleVectorOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        // 末尾的空格同 MLIR：custom<..> 什么也不打印，但前面照样留了空格
        alloc::format!(" {}, {} {}{} : {} ", p.value(self.v1), p.value(self.v2), print_position(&self.mask), p.attr_dict(&self.attrs, &[]), ssa.value(self.v1).ty())
    }
}
