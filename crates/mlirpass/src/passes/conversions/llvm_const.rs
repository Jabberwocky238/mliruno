//! 建 `llvm.mlir.constant` 的局部结构体：借着重写器与插入位置，按值的种类建常量。


use mlircontext::{Attribute, OpId, Scalar, Str, Type, ValueId};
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
    pub(super) fn int(self, ty: &Type<'static>, v: i64) -> ValueId {
        let value = match ty {
            Type::Shaped(_) => Attribute::Builtin { name: Str::from("dense"), body: Str::from(alloc::format!("<{v}>")), ty: Some(ty.clone()) },
            _ => Attribute::of_int(v as i128, ty.clone()),
        };
        let res = self.rw.ssa().interners().legacy_ty(ty);
        Cast::make(self.rw, self.before, &llvm::ConstantOp { value, res, ..Default::default() })
    }

    /// 下标 `v : index`，结果是 `t` 转换后的 `index` 类型
    pub(super) fn index(self, t: &LlvmTypes, v: i64) -> ValueId {
        let value = Attribute::of_int(v as i128, Type::Index);
        let res = self.rw.ssa().interners().legacy_ty(&t.index());
        Cast::make(self.rw, self.before, &llvm::ConstantOp { value, res, ..Default::default() })
    }

    /// 浮点字面量 `lit : ty`（形状类型写成 splat `dense<lit>`）
    pub(super) fn float(self, ty: &Type<'static>, lit: &str) -> ValueId {
        let value = match ty {
            Type::Shaped(_) => Attribute::Builtin { name: Str::from("dense"), body: Str::from(alloc::format!("<{lit}>")), ty: Some(ty.clone()) },
            _ => Scalar::parse(lit, ty).expect("浮点字面量").into_attr(ty.clone()),
        };
        let res = self.rw.ssa().interners().legacy_ty(ty);
        Cast::make(self.rw, self.before, &llvm::ConstantOp { value, res, ..Default::default() })
    }
}
