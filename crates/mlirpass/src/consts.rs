//! pass 层的常量查询与建常量（12.17.4-2）：值由常量 op（[`ConstantLike`]）定义时取它的值，
//! 新建常量 / 取值类型挂在改 IR 的句柄上。所有 pass 只经这两个操作 trait，不各写一份。

use mlircontext::{ApInt, Attribute, Op, Scalar, Type, ValueId};
use mlirformat::dialects::{arith, index, llvm};
use mlirformat::{At, ConstantLike, SsaCfg};

/// 值 `v` 是不是常量、是什么常量（MLIR `m_Constant` / `m_ConstantInt`）
pub(crate) trait ConstQuery {
    /// 由常量 op（`arith.constant`、`llvm.mlir.constant`、`index.constant`、`index.bool.constant`）定义时它的值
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
        op.get::<index::BoolConstantOp>().map(|c| c.value().clone())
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

/// 改 IR 的句柄（[`crate::Rewriter`]、转换用的 `Build`）上取类型、新建常量
pub(crate) trait IrBuild<'a> {
    /// 读 IR
    fn ir(&self) -> &SsaCfg<'a>;

    /// 在 `at` 处新建单结果 op `t`，返回它的结果
    fn new_value<T: Op<'a>>(&mut self, t: &T, at: At) -> ValueId;

    /// 值的类型（'static 副本）
    fn ty_of(&self, v: ValueId) -> Type<'static> {
        self.ir().value(v).ty().to_static()
    }

    /// `arith.constant k : index`
    fn index_const(&mut self, k: i64, at: At) -> ValueId {
        self.new_value(&arith::Constant { value: Attribute::index(k), result: Type::Index, ..Default::default() }, at)
    }

    /// `arith.constant k : i<w>`（`i1` 写成 `true` / `false`）
    fn int_const(&mut self, w: u32, k: i64, at: At) -> ValueId {
        let ty = Type::int(w);
        self.new_value(&arith::Constant { value: Attribute::integer(i128::from(k), ty.clone()), result: ty, ..Default::default() }, at)
    }

    /// `llvm.mlir.constant(k : i<w>) : i<w>`
    fn llvm_int_const(&mut self, w: u32, k: i64, at: At) -> ValueId {
        let ty = Type::int(w);
        self.new_value(&llvm::ConstantOp { value: Attribute::of_int(i128::from(k), ty.clone()), res: ty, ..Default::default() }, at)
    }
}

impl<'a> IrBuild<'a> for crate::Rewriter<'_, 'a> {
    fn ir(&self) -> &SsaCfg<'a> {
        self.ssa()
    }

    fn new_value<T: Op<'a>>(&mut self, t: &T, at: At) -> ValueId {
        let o = self.create_at(t, at);
        self.ssa().op(o).result(0)
    }
}
