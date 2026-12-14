//! 常量 op 的值（MLIR `ConstantLike`）：常量类 op 的结构体实现；[`ConstQuery`] 只经它取值（pass 层与方言层共用这一份）

use mlircontext::{ApInt, Attribute, Op, Scalar, Type, ValueId};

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
        op.get::<x86::ImmOp>().map(|c| Attribute::of_int(i128::from(c.value), c.res))
    }

    fn const_int(&self, v: ValueId) -> Option<ApInt> {
        let ty = self.value(v).ty();
        let (w, _) = ty.int_width()?;
        match self.const_attr(v)? {
            Attribute::Bool(b) => Some(ApInt::new(w, i128::from(b))),
            Attribute::Int { lit, .. } => Scalar::parse(&lit, ty)?.int(),
            _ => None,
        }
    }

    fn const_index(&self, v: ValueId) -> Option<i64> {
        if *self.value(v).ty() != Type::Index {
            return None;
        }
        self.const_int(v)?.as_i64()
    }
}

