//! 建 `llvm.mlir.constant` 的局部结构体：借着重写器与插入位置，按值的种类建常量。


use mlircontext::{Attr, AttrData, OpId, Sym, Ty, TypeData, ValueId, Context};
use mlirformat::{Scalar, Shaped};
use mlirformat::dialects::llvm;

use super::{Cast, LlvmTypes};
use crate::Rewriter;

/// 在 `before` 之前建 `llvm.mlir.constant`
pub(super) struct LlvmConst<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    before: OpId,
}

impl<'r, 's, 'a> LlvmConst<'r, 's, 'a> {
    pub(super) fn new(rw: &'r mut Rewriter<'s, 'a>, before: OpId) -> Self {
        Self { rw, before }
    }

    /// 整数 `v : ty`（形状类型写成 splat `dense<v>`）
    pub(super) fn int(self, ctx: &Context, ty: Ty, v: i64) -> ValueId {
        let value = match ty {
            _ if let Some(_s) = Shaped::of(ty, ctx) => AttrData::Builtin { name: ctx.sym("dense"), body: ctx.sym(&alloc::format!("<{v}>")), ty: Some(ty.clone()) },
            _ => ctx.attr(AttrData::int(v as i128, Some(ty.clone()))),
        };
        let res = ty;
        Cast::make(self.rw, self.before, &llvm::ConstantOp { value, res, ..Default::default() })
    }

    /// 下标 `v : index`，结果是 `t` 转换后的 `index` 类型
    pub(super) fn index(self, ctx: &Context, t: &LlvmTypes, v: i64) -> ValueId {
        let value = ctx.attr(AttrData::int(v as i128, Some(Ty::INDEX)));
        let res = t.index(ctx);
        Cast::make(self.rw, self.before, &llvm::ConstantOp { value, res, ..Default::default() })
    }

    /// 浮点字面量 `lit : ty`（形状类型写成 splat `dense<lit>`）
    pub(super) fn float(self, ctx: &Context, ty: Ty, lit: &str) -> ValueId {
        let value = match ty {
            _ if let Some(_s) = Shaped::of(ty, ctx) => AttrData::Builtin { name: ctx.sym("dense"), body: ctx.sym(&alloc::format!("<{lit}>")), ty: Some(ty.clone()) },
            _ => Scalar::parse(ctx, lit, ty).expect("浮点字面量").into_attr(ctx, ty.clone()),
        };
        let res = ty;
        Cast::make(self.rw, self.before, &llvm::ConstantOp { value, res, ..Default::default() })
    }
}
