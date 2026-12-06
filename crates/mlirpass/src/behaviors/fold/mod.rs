//! 行为"折叠"：op 能不能直接算成常量、或已有的值。
//!
//! - [`Fold`]：按具体 op 实现；常量操作数的值作为参数传入。`ConstantLike` 的 op 也实现它，返回自己的值，
//!   常量操作数的值就是这样取到的。也可以原地改写（[`Fold::fold_in_place`]，MLIR 里 fold 返回自己的结果的情形）。
//! - [`Materialize`]：把折叠得到的值做成常量 op，按具体的常量 op 实现，按方言登记（MLIR 的 `materializeConstant`）。
//! - 按 trait 的通用规则（[`FoldTable::fold`] 里，op 自己的实现折不动时）：
//!   - `IsIdempotent`：`f(x, x) → x`，`f(f(x)) → f(x)`；
//!   - `IsCommutative`：常量操作数挪到最后（原地修改）。

mod arith;
mod builtin;
mod complex;
mod math;
mod tensor;
#[cfg(test)]
mod test_arith;
#[cfg(test)]
mod test_builtin;
#[cfg(test)]
mod test_math;
mod ub;

pub(in crate::behaviors) use arith::{float_to_int, has_flags, int_to_float};
use ub::poison;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::{Attribute, Context, IdMap, IntoStatic, Op, OpId, OperationState, Traits, Type, ValueId};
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
    /// `consts[i]`：第 i 个操作数是常量时它的值。折不动返回 `None`
    fn fold(&self, ssa: &SsaCfg<'a>, op: OpId, consts: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>>;

    /// 原地改写：返回改写后的 op（同名、结果与 region 分组不变），由调用方写回；`fold` 折不动时才问。没有改动返回 `None`
    fn fold_in_place(&self, _ssa: &SsaCfg<'a>, _op: OpId, _consts: &[Option<Attribute<'static>>]) -> Option<Self>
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
    fn fold(&self, ssa: &SsaCfg<'_>, op: OpId, consts: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>>;

    /// 先 [`Fold::fold`]，折不动再原地改写并写回（op 只转换成结构体一次）
    fn fold_or_in_place(&self, ssa: &mut SsaCfg<'_>, op: OpId, consts: &[Option<Attribute<'static>>]) -> FoldOutcome;
}

trait MaterializeHandler: Send + Sync {
    /// (完整 op 名, 状态)
    fn state<'a>(&self, value: &Attribute<'static>, ty: &Type<'a>) -> Option<(String, OperationState<'a>)>;
}

struct Typed<T>(PhantomData<fn() -> T>);

impl<T: for<'a> Fold<'a>> FoldHandler for Typed<T> {
    fn fold(&self, ssa: &SsaCfg<'_>, op: OpId, consts: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        ssa.get::<T>(op)?.fold(ssa, op, consts)
    }

    fn fold_or_in_place(&self, ssa: &mut SsaCfg<'_>, op: OpId, consts: &[Option<Attribute<'static>>]) -> FoldOutcome {
        let Some(t) = ssa.get::<T>(op) else { return FoldOutcome::None };
        if let Some(r) = t.fold(ssa, op, consts) {
            return FoldOutcome::Replace(r);
        }
        match t.fold_in_place(ssa, op, consts) {
            Some(new) if ssa.update(op, &new).is_ok() => FoldOutcome::InPlace,
            _ => FoldOutcome::None,
        }
    }
}

impl<T: for<'a> Materialize<'a>> MaterializeHandler for Typed<T> {
    fn state<'a>(&self, value: &Attribute<'static>, ty: &Type<'a>) -> Option<(String, OperationState<'a>)> {
        let t = T::materialize(value, ty)?;
        Some((full_name::<T>(), t.state()))
    }
}

fn full_name<T: for<'a> Op<'a>>() -> String {
    alloc::format!("{}.{}", <T as Op<'static>>::DIALECT, <T as Op<'static>>::NAME)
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
        builtin::register(&mut t);
        complex::register(&mut t);
        arith::register(&mut t);
        math::register(&mut t);
        tensor::register(&mut t);
        t
    }

    /// 登记 `T` 的折叠（同名的旧登记被替换）
    pub fn add<T: for<'a> Fold<'a> + 'static>(&mut self) -> &mut Self {
        self.folds.insert(full_name::<T>(), Box::new(Typed::<T>(PhantomData)));
        self
    }

    /// 方言 `dialect` 的 op 折叠出的常量可以用 `T` 物化；同一方言登记多个时按登记顺序尝试，第一个做得出的胜出
    pub fn materialize_with<T: for<'a> Materialize<'a> + 'static>(&mut self, dialect: &str) -> &mut Self {
        self.constants.entry(String::from(dialect)).or_default().push(Box::new(Typed::<T>(PhantomData)));
        self
    }

    /// `ConstantLike` 的 op `op` 的值
    pub fn constant_value(&self, ctx: &Context, ssa: &SsaCfg<'_>, op: OpId) -> Option<Attribute<'static>> {
        let o = ssa.op(op);
        if !ctx.has_trait(o, Traits::CONSTANT_LIKE) || !o.operands().is_empty() {
            return None;
        }
        let h = self.folds.get(&**o.name())?;
        // 快路：常量 op 的值就是它的 `value` 属性（arith / complex.constant、写了值的 ub.poison），不转换成结构体
        if let Some(v) = o.prop("value").or_else(|| o.attr("value")).and_then(|a| a.value.as_ref()) {
            return Some(v.clone().into_static());
        }
        match h.fold(ssa, op, &[])?.as_mut_slice() {
            [Folded::Attr(a)] => Some(core::mem::replace(a, Attribute::Unit)),
            _ => None,
        }
    }

    /// 常量值 `value`、类型 `ty`、由方言 `dialect` 的 op 折叠而来：做成常量 op 的 (完整 op 名, 状态)
    pub fn materialize<'a>(&self, dialect: &str, value: &Attribute<'static>, ty: &Type<'a>) -> Option<(String, OperationState<'a>)> {
        self.constants.get(dialect)?.iter().find_map(|h| h.state(value, ty))
    }

    /// 折叠 `op`：先用 op 自己的实现，再用按 trait 的通用规则
    pub fn fold(&self, ctx: &Context, ssa: &mut SsaCfg<'_>, op: OpId) -> FoldOutcome {
        let h = self.folds.get(&**ssa.op(op).name());
        // 常量操作数的值只在用得到时取（op 自己的折叠、`IsCommutative`）
        let consts: Vec<Option<Attribute<'static>>> = if h.is_some() || ctx.has_trait(ssa.op(op), Traits::IS_COMMUTATIVE) {
            ssa.operands(op).iter().map(|&v| ssa.defining_op(v).and_then(|d| self.constant_value(ctx, ssa, d))).collect()
        } else {
            Vec::new()
        };
        if let Some(h) = h {
            match h.fold_or_in_place(ssa, op, &consts) {
                FoldOutcome::None => {}
                r => return r,
            }
        }
        if let Some(v) = idempotent(ctx, ssa, op) {
            return FoldOutcome::Replace(alloc::vec![Folded::Value(v)]);
        }
        if commutative(ctx, ssa, op, &consts) {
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
fn commutative(ctx: &Context, ssa: &mut SsaCfg<'_>, op: OpId, consts: &[Option<Attribute<'static>>]) -> bool {
    if !ctx.has_trait(ssa.op(op), Traits::IS_COMMUTATIVE) {
        return false;
    }
    let vs = ssa.operands(op).to_vec();
    let mut order: Vec<usize> = (0..vs.len()).collect();
    order.sort_by_key(|&i| consts[i].is_some());
    if order.iter().enumerate().all(|(i, &j)| i == j) {
        return false;
    }
    for (i, j) in order.into_iter().enumerate() {
        ssa.set_operand(op, i, vs[j]);
    }
    true
}
