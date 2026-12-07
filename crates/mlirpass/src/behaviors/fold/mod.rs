//! 行为"折叠"：op 能不能直接算成常量、或已有的值。
//!
//! - [`Fold`]：按具体 op 实现；常量操作数的值作为参数传入。`ConstantLike` 的 op 也实现它，返回自己的值，
//!   常量操作数的值就是这样取到的。也可以原地改写（[`Fold::fold_in_place`]，MLIR 里 fold 返回自己的结果的情形）。
//! - [`Materialize`]：把折叠得到的值做成常量 op，按具体的常量 op 实现，按方言登记（MLIR 的 `materializeConstant`）。
//! - 按 trait 的通用规则（[`FoldTable::fold`] 里，op 自己的实现折不动时）：
//!   - `IsIdempotent`：`f(x, x) → x`，`f(f(x)) → f(x)`；
//!   - `IsCommutative`：常量操作数挪到最后（原地修改）。

mod affine;
mod arith;
mod builtin;
mod complex;
mod index;
mod llvm;
mod math;
mod vector;
mod memref;
mod tensor;
#[cfg(test)]
mod test_arith;
#[cfg(test)]
mod test_builtin;
#[cfg(test)]
mod test_math;
mod ub;

pub(in crate::behaviors) use arith::{float_to_int, has_flags, int_to_float};
pub(in crate::behaviors) use vector::mask_format;
use ub::poison;

use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use super::Typed;
use mlircontext::{Attribute, Const, Context, IdMap, IntoStatic, Op, OpId, OperationState, Traits, Type, ValueId};
use mlirformat::SsaCfg;

/// 一个结果折叠成什么
#[derive(Debug, Clone, PartialEq)]
pub enum Folded {
    /// 已有的值
    Value(ValueId),
    /// 常量
    Attr(Attribute<'static>),
}

/// 折叠的结果
#[derive(Debug, Clone, PartialEq)]
pub enum FoldOutcome {
    /// 折不动
    None,
    /// op 被原地改写（如交换律挪了操作数），仍然保留
    InPlace,
    /// 每个结果折叠成什么；op 可以删掉
    Replace(Vec<Folded>),
}

/// 行为"折叠"：按具体 op 实现
pub trait Fold<'a>: Op<'a> {
    /// `consts[i]`：第 i 个操作数是常量时它的值（借自 IR，折出的常量要 `into_static`）。折不动返回 `None`
    fn fold(&self, ssa: &SsaCfg<'a>, op: OpId, consts: &[Option<&Attribute<'a>>]) -> Option<Vec<Folded>>;

    /// 原地改写：返回改写后的 op（同名、结果与 region 分组不变），由调用方写回；`fold` 折不动时才问。没有改动返回 `None`
    fn fold_in_place(&self, _ssa: &SsaCfg<'a>, _op: OpId, _consts: &[Option<&Attribute<'a>>]) -> Option<Self>
    where
        Self: Sized,
    {
        None
    }
}

/// 行为"物化常量"：按具体的常量 op 实现
pub trait Materialize<'a>: Op<'a> + Sized {
    /// 值为 `value`、类型为 `ty` 的常量 op；做不出返回 `None`
    fn materialize(value: &Attribute<'static>, ty: &Type<'a>) -> Option<Self>;
}

trait FoldHandler: Send + Sync {
    /// 没有常量操作数时折叠（常量 op 取自己的值）
    fn fold_alone(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<Vec<Folded>>;

    /// 先 [`Fold::fold`]，折不动再原地改写并写回（op 只转换成结构体一次）；常量操作数的值从 `table` 取，借自 IR
    fn fold_or_in_place(&self, table: &FoldTable, ctx: &Context, ssa: &mut SsaCfg<'_>, op: OpId) -> FoldOutcome;

    /// 给定各操作数的常量值折叠，不改 IR（不做原地改写）
    fn fold_with<'a>(&self, ssa: &SsaCfg<'a>, op: OpId, consts: &[Option<&Attribute<'a>>]) -> Option<Vec<Folded>>;
}

trait MaterializeHandler: Send + Sync {
    /// (完整 op 名, 状态)
    fn state<'a>(&self, value: &Attribute<'static>, ty: &Type<'a>) -> Option<(String, OperationState<'a>)>;
}

impl<T: for<'a> Fold<'a>> FoldHandler for Typed<T> {
    fn fold_alone(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<Vec<Folded>> {
        ssa.get::<T>(op)?.fold(ssa, op, &[])
    }

    fn fold_or_in_place(&self, table: &FoldTable, ctx: &Context, ssa: &mut SsaCfg<'_>, op: OpId) -> FoldOutcome {
        let Some(t) = ssa.get::<T>(op) else { return FoldOutcome::None };
        let new = {
            let ssa = &*ssa;
            let held: Vec<Option<Cow<'_, Attribute<'_>>>> = ssa.operands(op).iter().map(|&v| ssa.defining_op(v).and_then(|d| table.constant_ref(ctx, ssa, d))).collect();
            let consts: Vec<Option<&Attribute<'_>>> = held.iter().map(|c| c.as_deref()).collect();
            if let Some(r) = t.fold(ssa, op, &consts) {
                return FoldOutcome::Replace(r);
            }
            t.fold_in_place(ssa, op, &consts)
        };
        match new {
            Some(new) if ssa.update(op, &new).is_ok() => FoldOutcome::InPlace,
            _ => FoldOutcome::None,
        }
    }

    fn fold_with<'a>(&self, ssa: &SsaCfg<'a>, op: OpId, consts: &[Option<&Attribute<'a>>]) -> Option<Vec<Folded>> {
        ssa.get::<T>(op)?.fold(ssa, op, consts)
    }
}

impl<T: for<'a> Materialize<'a>> MaterializeHandler for Typed<T> {
    fn state<'a>(&self, value: &Attribute<'static>, ty: &Type<'a>) -> Option<(String, OperationState<'a>)> {
        let t = T::materialize(value, ty)?;
        Some((Typed::<T>::name(), t.state()))
    }
}

/// "折叠"的注册表：完整 op 名 → 折叠实现；方言名 → 物化常量的实现。由用到它的 pass 保存
#[derive(Default)]
pub struct FoldTable {
    folds: IdMap<String, Box<dyn FoldHandler>>,
    constants: IdMap<String, Vec<Box<dyn MaterializeHandler>>>,
}

impl FoldTable {
    /// 空表
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记了上游方言全部实现的表
    pub fn upstream() -> Self {
        let mut t = Self::new();
        ub::register(&mut t);
        affine::register(&mut t);
        builtin::register(&mut t);
        complex::register(&mut t);
        arith::register(&mut t);
        index::register(&mut t);
        llvm::register(&mut t);
        math::register(&mut t);
        vector::register(&mut t);
        memref::register(&mut t);
        tensor::register(&mut t);
        t
    }

    /// 登记 `T` 的折叠（同名的旧登记被替换）
    pub fn add<T: for<'a> Fold<'a> + 'static>(&mut self) -> &mut Self {
        self.folds.insert(Typed::<T>::name(), Box::new(Typed::<T>::new()));
        self
    }

    /// 方言 `dialect` 的 op 折叠出的常量可以用 `T` 物化；同一方言登记多个时按登记顺序尝试，第一个做得出的胜出
    pub fn materialize_with<T: for<'a> Materialize<'a> + 'static>(&mut self, dialect: &str) -> &mut Self {
        self.constants.entry(String::from(dialect)).or_default().push(Box::new(Typed::<T>::new()));
        self
    }

    /// `ConstantLike` 的 op `op` 的值
    pub fn constant_value(&self, ctx: &Context, ssa: &SsaCfg<'_>, op: OpId) -> Option<Attribute<'static>> {
        self.constant_ref(ctx, ssa, op).map(|c| c.into_owned().into_static())
    }

    /// 值 `v` 由常量 op 定义时它的值（MLIR 的 `m_Constant`）；取整数、bool 等用 [`Const`] 的方法
    pub fn constant_of<'a>(&self, ctx: &Context, ssa: &SsaCfg<'a>, v: ValueId) -> Option<Const<'a>> {
        let a = self.constant_ref(ctx, ssa, ssa.defining_op(v)?)?;
        Const::try_from(&*a).ok()
    }

    /// 同 [`Self::constant_value`]，尽量借用 IR 里的属性：常量 op 的值就是它的 `value` 属性时（arith / complex.constant、
    /// 写了值的 ub.poison）不复制、也不转换成结构体；否则用它的折叠算出来。要留到改 IR 之后的值自己 `into_owned().into_static()`
    pub fn constant_ref<'s, 'a>(&self, ctx: &Context, ssa: &'s SsaCfg<'a>, op: OpId) -> Option<Cow<'s, Attribute<'a>>> {
        let o = ssa.op(op);
        if !ctx.has_trait(o, Traits::CONSTANT_LIKE) || !o.operands().is_empty() {
            return None;
        }
        let h = self.folds.get(&**o.name())?;
        if let Some(v) = o.prop("value").or_else(|| o.attr("value")).and_then(|a| a.value.as_ref()) {
            return Some(Cow::Borrowed(v));
        }
        match h.fold_alone(ssa, op)?.as_mut_slice() {
            [Folded::Attr(a)] => Some(Cow::Owned(core::mem::replace(a, Attribute::Unit))),
            _ => None,
        }
    }

    /// 常量值 `value`、类型 `ty`、由方言 `dialect` 的 op 折叠而来：做成常量 op 的 (完整 op 名, 状态)
    pub fn materialize<'a>(&self, dialect: &str, value: &Attribute<'static>, ty: &Type<'a>) -> Option<(String, OperationState<'a>)> {
        self.constants.get(dialect)?.iter().find_map(|h| h.state(value, ty))
    }

    /// 按给定的操作数常量值 `consts` 折叠 `op`，不改 IR（MLIR 的 `Operation::fold(operands, results)` 中不原地改写的部分，
    /// 供 sccp 这类用分析出的常量折叠的 pass）：先用 op 自己的实现，再用 `IsIdempotent`
    pub fn fold_with<'a>(&self, ctx: &Context, ssa: &SsaCfg<'a>, op: OpId, consts: &[Option<&Attribute<'a>>]) -> Option<Vec<Folded>> {
        if let Some(r) = self.folds.get(&**ssa.op(op).name()).and_then(|h| h.fold_with(ssa, op, consts)) {
            return Some(r);
        }
        idempotent(ctx, ssa, op).map(|v| alloc::vec![Folded::Value(v)])
    }

    /// 折叠 `op`：先用 op 自己的实现，再用按 trait 的通用规则
    pub fn fold(&self, ctx: &Context, ssa: &mut SsaCfg<'_>, op: OpId) -> FoldOutcome {
        if let Some(h) = self.folds.get(&**ssa.op(op).name()) {
            match h.fold_or_in_place(self, ctx, ssa, op) {
                FoldOutcome::None => {}
                r => return r,
            }
        }
        if let Some(v) = idempotent(ctx, ssa, op) {
            return FoldOutcome::Replace(alloc::vec![Folded::Value(v)]);
        }
        if commutative(self, ctx, ssa, op) {
            return FoldOutcome::InPlace;
        }
        FoldOutcome::None
    }
}

/// `IsIdempotent`：`f(x, x) → x`；`f(f(x)) → f(x)`（内层与外层同种、同属性）
fn idempotent(ctx: &Context, ssa: &SsaCfg<'_>, op: OpId) -> Option<ValueId> {
    let o = ssa.op(op);
    if !ctx.has_trait(o, Traits::IS_IDEMPOTENT) || ssa.results(op).len() != 1 {
        return None;
    }
    match *ssa.operands(op) {
        [a, b] if a == b => Some(a),
        [a] => {
            let inner = ssa.defining_op(a)?;
            let i = ssa.op(inner);
            (i.name() == o.name() && i.attrs() == o.attrs() && i.props() == o.props()).then_some(a)
        }
        _ => None,
    }
}

/// `IsCommutative`：把常量操作数稳定地挪到最后；有改动返回 `true`
fn commutative(table: &FoldTable, ctx: &Context, ssa: &mut SsaCfg<'_>, op: OpId) -> bool {
    if !ctx.has_trait(ssa.op(op), Traits::IS_COMMUTATIVE) {
        return false;
    }
    let vs = ssa.operands(op).to_vec();
    let is_const: Vec<bool> = vs.iter().map(|&v| ssa.defining_op(v).is_some_and(|d| table.constant_ref(ctx, ssa, d).is_some())).collect();
    let mut order: Vec<usize> = (0..vs.len()).collect();
    order.sort_by_key(|&i| is_const[i]);
    if order.iter().enumerate().all(|(i, &j)| i == j) {
        return false;
    }
    for (i, j) in order.into_iter().enumerate() {
        ssa.set_operand(op, i, vs[j]);
    }
    true
}
