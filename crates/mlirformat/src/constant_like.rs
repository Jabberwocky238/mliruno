//! 常量 op 的值（MLIR `ConstantLike`）：常量类 op 的结构体实现；[`ConstQuery`] 只经它取值（pass 层与方言层共用这一份）

use mlircontext::{ApInt, Attribute, Const, Op, Scalar, Type, ValueId};

use crate::dialects::{arith, index, llvm};
#[cfg(feature = "dialect-x86")]
use crate::dialects::x86;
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
        #[cfg(feature = "dialect-x86")]
        if let Some(c) = op.get::<x86::ImmOp>() {
            return Some(Attribute::of_int(i128::from(c.value), self.interners().legacy_type(c.res).clone()));
        }
        None
    }

    fn const_int(&self, v: ValueId) -> Option<ApInt> {
        match const_attr_ref(self, v) {
            Some(a) => a.int_at(self.value(v).ty()),
            None => self.const_attr(v)?.int_at(self.value(v).ty()),
        }
    }

    fn const_u64(&self, v: ValueId) -> Option<u64> {
        if !matches!(self.value(v).ty(), Type::Integer { width: 1..=64, .. }) {
            return None;
        }
        Some(self.const_int(v)?.bits() as u64)
    }

    fn const_splat(&self, v: ValueId) -> Option<Scalar> {
        let k = match const_attr_ref(self, v) {
            Some(a) => Const::try_from(a).ok()?,
            None => Const::try_from(&self.const_attr(v)?).ok()?,
        };
        let first = *k.values.first()?;
        k.values.iter().all(|x| *x == first).then_some(first)
    }

    fn const_index(&self, v: ValueId) -> Option<i64> {
        if self.value(v).ty_id() != mlircontext::Ty::INDEX {
            return None;
        }
        self.const_int(v)?.as_i64()
    }
}

/// 四种常量 op（`arith.constant`、`llvm.mlir.constant`、`index.constant`、`index.bool.constant`）的值属性，直接从 op 上借用：
/// 只按名字认 op（`is`），不经 `get` 建结构体、不克隆属性。别的（`x86.imm` 等）为 `None`，由调用方退回 [`ConstQuery::const_attr`]。
/// 编译速度：`const_int` / `const_splat` 原来每次都 `get` 出整个常量结构体（克隆值属性）再克隆一遍，只为读一个整数（统筹采样：
/// regex_lite release instcombine 里 ConstQuery::const_int / const_attr 累计 6.8%，经 from_attr 克隆 Attribute 约 3%）
fn const_attr_ref<'s, 'a>(ssa: &'s SsaCfg<'a>, v: ValueId) -> Option<&'s Attribute<'a>> {
    let op = ssa.op(ssa.value(v).defining_op()?);
    if !(op.is::<arith::Constant>() || op.is::<llvm::ConstantOp>() || op.is::<index::ConstantOp>() || op.is::<index::BoolConstantOp>()) {
        return None;
    }
    let d = op.data();
    d.prop_or_attr(ssa.interners(), "value")
}
