//! 常量 op 的值（MLIR `ConstantLike`）：常量类 op 的结构体实现；[`ConstQuery`] 只经它取值（pass 层与方言层共用这一份）

use mlircontext::{ApInt, Attribute, Const, Op, Scalar, Type, ValueId};

use crate::dialects::{arith, index, llvm, x86};
use crate::SsaCfg;

/// 常量 op（`arith.constant`、`llvm.mlir.constant`、`index.constant`、`index.bool.constant`）：值属性
pub trait ConstantLike<'a>: Op<'a> {
    fn value(&self) -> &Attribute<'static>;
}

/// 值 `v` 是不是常量、是什么常量（MLIR `m_Constant` / `m_ConstantInt`）
pub trait ConstQuery {
    /// 由常量 op（`arith.constant`、`llvm.mlir.constant`、`index.constant`、`index.bool.constant`、`x86.imm`）定义时它的值
    fn const_attr(&self, v: ValueId) -> Option<Attribute<'static>>;

    /// 整数（含 `index`、`i1`）标量常量的值，按 `v` 的类型位宽解释；有符号 / 无符号由调用方取 `as_i64` / `as_u64`
    fn const_int(&self, v: ValueId) -> Option<ApInt>;

    /// `index` 类型标量常量的值（按有符号）
    fn const_index(&self, v: ValueId) -> Option<i64>;

    /// 整数类型（1..=64 位，不含 `index`）标量常量的值，低位零扩展成 `u64`（llvm 层 pass 常用的形式）
    fn const_u64(&self, v: ValueId) -> Option<u64>;

    /// 常量的元素全都相同（splat；标量常量也算）时那个元素（MLIR `getScalarConstantAttrFromDenseSplat`）
    fn const_splat(&self, v: ValueId) -> Option<Scalar>;
}

impl ConstQuery for SsaCfg<'_> {
    fn const_attr(&self, v: ValueId) -> Option<Attribute<'static>> {
        let op = self.op(self.value(v).defining_op()?);
        if let Some(c) = op.get::<arith::Constant>() {
            return Some(c.value().clone());
        }
        if let Some(c) = op.get::<llvm::ConstantOp>() {
            return Some(c.value().clone());
        }
        if let Some(c) = op.get::<index::ConstantOp>() {
            return Some(c.value().clone());
        }
        if let Some(c) = op.get::<index::BoolConstantOp>() {
            return Some(c.value().clone());
        }
        // x86 的立即数伪 op：值是字段里的整数
        op.get::<x86::ImmOp>().map(|c| Attribute::of_int(i128::from(c.value), self.interners().legacy_type(c.res).clone()))
    }

    fn const_int(&self, v: ValueId) -> Option<ApInt> {
        self.const_attr(v)?.int_at(self.value(v).ty())
    }

    fn const_u64(&self, v: ValueId) -> Option<u64> {
        if !matches!(self.value(v).ty(), Type::Integer { width: 1..=64, .. }) {
            return None;
        }
        Some(self.const_int(v)?.bits() as u64)
    }

    fn const_splat(&self, v: ValueId) -> Option<Scalar> {
        let k = Const::try_from(&self.const_attr(v)?).ok()?;
        let first = *k.values.first()?;
        k.values.iter().all(|x| *x == first).then_some(first)
    }

    fn const_index(&self, v: ValueId) -> Option<i64> {
        if *self.value(v).ty() != Type::Index {
            return None;
        }
        self.const_int(v)?.as_i64()
    }
}

