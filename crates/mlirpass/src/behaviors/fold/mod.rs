//! 行为"折叠"：op 能不能直接算成常量、或已有的值。
//!
//! - [`Fold`]：按具体 op 实现；常量操作数的值作为参数传入。`ConstantLike` 的 op 也实现它，返回自己的值，
//!   常量操作数的值就是这样取到的。也可以原地改写（[`Fold::fold_in_place`]，MLIR 里 fold 返回自己的结果的情形）。
//! - [`Materialize`]：把折叠得到的值做成常量 op，按具体的常量 op 实现，按方言登记（MLIR 的 `materializeConstant`）。
//! - 按 trait 的通用规则（[`Folds::fold`] 里，op 自己的实现折不动时）：
//!   - `IsIdempotent`：`f(x, x) → x`，`f(f(x)) → f(x)`；
//!   - `IsCommutative`：常量操作数挪到最后（原地修改）。

mod affine;
mod arith;
mod builtin;
mod bufferization;
mod complex;
mod index;
mod linalg;
mod llvm;
mod math;
mod vector;
mod memref;
mod quant;

pub(crate) use memref::{cast_foldable_into_consumer, strides_and_offset};
mod tensor;
mod tosa;
#[cfg(test)]
mod test_arith;
#[cfg(test)]
mod test_builtin;
#[cfg(test)]
mod test_math;
#[cfg(test)]
mod test_rows;
mod ub;

pub(in crate::behaviors) use arith::{float_to_int, has_flags, int_to_float};
pub(in crate::behaviors) use vector::mask_format;
use ub::poison;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::marker::PhantomData;

use super::{Behaviors, OpRow, Typed};
use crate::consts::CtxBuild;
use mlircontext::{Attr, AttrData, Context, Op, Operation, OpId, Traits, Ty, ValueId};
use mlirformat::{ApInt, Const};
use mlirformat::dialects;
use mlircontext::StaticSingleAssignment;

/// 一个结果折叠成什么
#[derive(Debug, Clone, PartialEq)]
pub enum Folded {
    /// 已有的值
    Value(ValueId),
    /// 常量
    Attr(Attr),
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

/// 单结果 op 折成已有的值 `v`
fn value(v: ValueId) -> Option<Vec<Folded>> {
    Some(alloc::vec![Folded::Value(v)])
}

/// 第 `i` 个操作数整个是 poison
fn is_poison(ctx: &Context, c: &[Option<Attr>], i: usize) -> bool {
    c.get(i).copied().flatten().is_some_and(|a| ctx.is_poison(a))
}

/// 行为"折叠"：按具体 op 实现
pub trait Fold<'a>: Op {
    /// `consts[i]`：第 i 个操作数是常量时它的值（借自 IR，折出的常量要 `into_static`）。折不动返回 `None`
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, consts: &[Option<Attr>]) -> Option<Vec<Folded>>;

    /// 便宜的预判，不转换出结构体：为假时 [`Self::fold`] 与 [`Self::fold_in_place`] 一定都折不动。默认为真
    fn may_fold(_ssa: &StaticSingleAssignment<'_>, _op: OpId) -> bool
    where
        Self: Sized,
    {
        true
    }

    /// 原地改写：返回改写后的 op（同名、结果与 region 分组不变），由调用方写回；`fold` 折不动时才问。没有改动返回 `None`
    fn fold_in_place(&self, _ssa: &StaticSingleAssignment<'_>, _op: OpId, _consts: &[Option<Attr>]) -> Option<Self>
    where
        Self: Sized,
    {
        None
    }
}

/// 行为"物化常量"：按具体的常量 op 实现
pub trait Materialize<'a>: Op + Sized {
    /// 值为 `value`、类型为 `ty` 的常量 op；做不出返回 `None`。`ssa` 用来取 `ty` 的结构
    fn materialize(ssa: &StaticSingleAssignment<'_>, value: Attr, ty: Ty) -> Option<Self>;
}

/// 先折叠，折不动再原地改写：折出结果为 `Err`，否则为原地改写后的 op（没改动为 `None`）
fn fold_consts<'a, T: Fold<'a>>(t: &T, ssa: &StaticSingleAssignment<'_>, op: OpId, consts: &[Option<Attr>]) -> Result<Option<T>, Vec<Folded>> {
    match t.fold(ssa, op, consts) {
        Some(r) => Err(r),
        None => Ok(t.fold_in_place(ssa, op, consts)),
    }
}

/// 操作数个数不超过它时，折叠用的常量表放在栈上
const SMALL: usize = 4;

pub trait FoldHandler: Send + Sync {
    /// 没有常量操作数时折叠（常量 op 取自己的值）
    fn fold_alone(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Vec<Folded>>;

    /// 先 [`Fold::fold`]，折不动再原地改写并写回（op 只转换成结构体一次）；常量操作数的值从 `folds` 取，借自 IR
    fn fold_or_in_place(&self, folds: Folds<'_>, ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> FoldOutcome;

    /// 给定各操作数的常量值折叠，不改 IR（不做原地改写）
    fn fold_with<'a>(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, consts: &[Option<Attr>]) -> Option<Vec<Folded>>;
}

pub trait MaterializeHandler: Send + Sync {
    /// 物化出的常量 op（还没放进 IR）
    fn state<'a>(&self, ssa: &StaticSingleAssignment<'_>, value: Attr, ty: Ty) -> Option<Operation>;
}

/// `op`（结构体为 `t`）的常量操作数的值从 `folds` 取，交给 `fold`（折出结果为 `Err`，否则为原地改写后的 op），按结果写回
fn apply<T: Op>(folds: Folds<'_>, ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, op: OpId, t: &T, fold: impl FnOnce(&T, &StaticSingleAssignment<'_>, &[Option<Attr>]) -> Result<Option<T>, Vec<Folded>>) -> FoldOutcome {
    let r = {
        let ssa = &*ssa;
        let operands = ssa.op(op).operands();
        let konst = |v: ValueId| ssa.value(v).defining_op().and_then(|d| folds.constant_ref(ctx, ssa, d));
        // 操作数不多时放在栈上，不分配
        if operands.len() <= SMALL {
            let held: [Option<Attr>; SMALL] = core::array::from_fn(|i| operands.get(i).and_then(|&v| konst(v)));
            fold(t, ssa, &held[..operands.len()])
        } else {
            let held: Vec<Option<Attr>> = operands.iter().map(|&v| konst(v)).collect();
            fold(t, ssa, &held)
        }
    };
    match r {
        Err(r) => FoldOutcome::Replace(r),
        Ok(Some(new)) if ssa.op_mut(op).update(&new).is_ok() => FoldOutcome::InPlace,
        Ok(_) => FoldOutcome::None,
    }
}

/// op `T` 的折叠由函数 `f` 给的一项（见 [`OpRow::fold_with`]）
struct ByFn<T, F> {
    f: F,
    _o: PhantomData<fn() -> T>,
}

impl<T: Op, F: Fn(&T, &StaticSingleAssignment<'_>, &[Option<Attr>]) -> Option<Vec<Folded>> + Send + Sync> FoldHandler for ByFn<T, F> {
    fn fold_alone(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Vec<Folded>> {
        self.fold_with(ssa, op, &[])
    }

    fn fold_or_in_place(&self, folds: Folds<'_>, ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> FoldOutcome {
        let Some(t) = ssa.op(op).get::<T>() else { return FoldOutcome::None };
        apply(folds, ctx, ssa, op, &t, |t, ssa, c| (self.f)(t, ssa, c).map_or(Ok(None), Err))
    }

    fn fold_with<'a>(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, consts: &[Option<Attr>]) -> Option<Vec<Folded>> {
        (self.f)(&ssa.op(op).get::<T>()?, ssa, consts)
    }
}

impl<T: for<'a> Fold<'a>> FoldHandler for Typed<T> {
    fn fold_alone(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Vec<Folded>> {
        ssa.op(op).get::<T>()?.fold(ssa, op, &[])
    }

    fn fold_or_in_place(&self, folds: Folds<'_>, ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> FoldOutcome {
        let may = T::may_fold(ssa, op);
        // 测试里照旧折一遍，断言确实折不动
        if !may && !cfg!(debug_assertions) {
            return FoldOutcome::None;
        }
        let Some(t) = ssa.op(op).get::<T>() else { return FoldOutcome::None };
        apply(folds, ctx, ssa, op, &t, |t, ssa, consts| {
            let r = fold_consts(t, ssa, op, consts);
            debug_assert!(may || matches!(r, Ok(None)), "预判折不动，却折动了");
            r
        })
    }

    fn fold_with<'a>(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, consts: &[Option<Attr>]) -> Option<Vec<Folded>> {
        ssa.op(op).get::<T>()?.fold(ssa, op, consts)
    }
}

impl<T: for<'a> Materialize<'a>> MaterializeHandler for Typed<T> {
    fn state<'a>(&self, ssa: &StaticSingleAssignment<'_>, value: Attr, ty: Ty) -> Option<Operation> {
        let t = T::materialize(ssa, value, ty)?;
        Some(t.to_op(ssa.ctx()))
    }
}

/// "折叠"一列的视图
#[derive(Clone, Copy)]
pub struct Folds<'b>(&'b Behaviors);

impl Behaviors {
    /// "折叠"一列
    #[inline]
    pub fn fold(&self) -> Folds<'_> {
        Folds(self)
    }

    /// 方言 `dialect` 的 op 折叠出的常量可以用 `T` 物化；同一方言登记多个时按登记顺序尝试，第一个做得出的胜出
    pub fn materialize_with<T: for<'a> Materialize<'a> + 'static>(&mut self, dialect: &str) -> &mut Self {
        self.constants.push(String::from(dialect), Box::new(Typed::<T>::new()));
        self
    }
}

impl<T: Op + 'static> OpRow<'_, T> {
    /// 登记折叠
    pub fn fold(self) -> Self
    where
        T: for<'a> Fold<'a>,
    {
        self.set(|r| r.fold = Some(Box::new(Typed::<T>::new())))
    }

    /// 登记折叠 `f`（op、IR、各操作数的常量值，见 [`Fold::fold`]）：一行就写完的折叠用它，不各写一份 [`Fold`]
    pub fn fold_with(self, f: impl Fn(&T, &StaticSingleAssignment<'_>, &[Option<Attr>]) -> Option<Vec<Folded>> + Send + Sync + 'static) -> Self {
        self.set(|r| r.fold = Some(Box::new(ByFn { f, _o: PhantomData })))
    }
}

/// 登记上游方言的折叠与常量物化
pub(super) fn register(b: &mut Behaviors) {
    linalg::register(b);
    tosa::register(b);
    tensor::register(b);
    math::register(b);
    llvm::register(b);
    index::register(b);
    complex::register(b);
    arith::register(b);
    b.op::<dialects::bufferization::ToTensorOp>().fold();
    b.op::<dialects::bufferization::ToBufferOp>().fold();
    b.op::<dialects::bufferization::CloneOp>().fold();
    b.op::<dialects::ub::PoisonOp>().fold();
    b.materialize_with::<dialects::ub::PoisonOp>("ub");
    b.op::<dialects::affine::ApplyOp>().fold();
    b.op::<dialects::affine::MinOp>().fold();
    b.op::<dialects::affine::MaxOp>().fold();
    b.op::<dialects::affine::LinearizeIndexOp>().fold();
    b.op::<dialects::affine::DelinearizeIndexOp>().fold();
    b.op::<dialects::quant::DequantizeCastOp>().fold();
    b.op::<dialects::quant::QuantizeCastOp>().fold();
    b.op::<dialects::quant::StorageCastOp>().fold();
    b.materialize_with::<dialects::arith::Constant>("affine");
    b.op::<dialects::builtin::UnrealizedConversionCast>().fold();
    // `ComplexDialect::materializeConstant`：先 `complex.constant`，再 `arith.constant`
    b.materialize_with::<dialects::complex::ConstantOp>("complex");
    b.materialize_with::<dialects::arith::Constant>("complex");
    // `ArithDialect::materializeConstant`：poison 物化成 `ub.poison`，其余用 `arith.constant`
    b.materialize_with::<dialects::ub::PoisonOp>("arith");
    b.materialize_with::<dialects::arith::Constant>("arith");
    b.materialize_with::<dialects::index::BoolConstantOp>("index");
    b.materialize_with::<dialects::index::ConstantOp>("index");
    b.materialize_with::<dialects::llvm::AddressOfOp>("llvm");
    b.materialize_with::<dialects::llvm::DSOLocalEquivalentOp>("llvm");
    b.materialize_with::<dialects::llvm::MetadataAsValueOp>("llvm");
    b.materialize_with::<dialects::llvm::ZeroOp>("llvm");
    b.materialize_with::<dialects::llvm::PoisonOp>("llvm");
    b.materialize_with::<dialects::llvm::UndefOp>("llvm");
    b.materialize_with::<dialects::llvm::ConstantOp>("llvm");
    // `MathDialect::materializeConstant`：poison 物化成 `ub.poison`，其余用 `arith.constant`
    b.materialize_with::<dialects::ub::PoisonOp>("math");
    b.materialize_with::<dialects::arith::Constant>("math");
    b.op::<dialects::vector::BroadcastOp>().fold();
    b.op::<dialects::vector::ConstantMaskOp>().fold();
    b.op::<dialects::vector::InsertOp>().fold();
    b.op::<dialects::vector::ExtractOp>().fold();
    b.op::<dialects::vector::TransposeOp>().fold();
    b.op::<dialects::vector::ShapeCastOp>().fold();
    b.op::<dialects::vector::ExtractStridedSliceOp>().fold();
    b.op::<dialects::vector::InsertStridedSliceOp>().fold();
    b.op::<dialects::vector::Shuffle>().fold();
    b.op::<dialects::vector::FromElementsOp>().fold();
    b.op::<dialects::vector::ToElementsOp>().fold();
    b.op::<dialects::vector::MultiDimReductionOp>().fold();
    b.op::<dialects::vector::BitCastOp>().fold();
    b.op::<dialects::vector::TransferReadOp>().fold();
    b.op::<dialects::vector::TransferWriteOp>().fold();
    // `VectorDialect::materializeConstant`：poison 物化成 `ub.poison`，其余用 `arith.constant`
    b.materialize_with::<dialects::ub::PoisonOp>("vector");
    b.materialize_with::<dialects::arith::Constant>("vector");
    b.op::<dialects::memref::AssumeAlignmentOp>().fold();
    b.op::<dialects::memref::CastOp>().fold();
    b.op::<dialects::memref::CopyOp>().fold();
    b.op::<dialects::memref::DeallocOp>().fold();
    b.op::<dialects::memref::DimOp>().fold();
    b.op::<dialects::memref::ExpandShapeOp>().fold();
    b.op::<dialects::memref::CollapseShapeOp>().fold();
    b.op::<dialects::memref::SubViewOp>().fold();
    b.op::<dialects::memref::ExtractStridedMetadataOp>().fold();
    b.op::<dialects::memref::LoadOp>().fold();
    b.op::<dialects::memref::MemorySpaceCastOp>().fold();
    b.op::<dialects::memref::PrefetchOp>().fold();
    b.op::<dialects::memref::RankOp>().fold();
    b.op::<dialects::memref::ReinterpretCastOp>().fold();
    b.op::<dialects::memref::StoreOp>().fold();
    b.op::<dialects::memref::TransposeOp>().fold();
    b.op::<dialects::memref::ViewOp>().fold();
    b.op::<dialects::memref::AtomicRMWOp>().fold();
    b.materialize_with::<dialects::arith::Constant>("memref");
    // `TensorDialect::materializeConstant`：先 `arith.constant`，再 `complex.constant`
    b.materialize_with::<dialects::arith::Constant>("tensor");
    b.materialize_with::<dialects::complex::ConstantOp>("tensor");
}

impl<'b> Folds<'b> {
    /// `op` 登记了折叠
    pub(crate) fn covers(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        self.handler(ssa, op).is_some()
    }

    fn handler(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<&'b dyn FoldHandler> {
        self.0.row(ssa, op)?.fold.as_deref()
    }

    /// `ConstantLike` 的 op `op` 的值
    pub fn constant_value(self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Attr> {
        self.constant_ref(ctx, ssa, op)
    }

    /// 值 `v` 由常量 op（`ConstantLike`）定义时它的值（MLIR 的 `m_Constant`），复制出来
    pub fn constant_attr(self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<Attr> {
        self.constant_value(ctx, ssa, ssa.value(v).defining_op()?)
    }

    /// 值 `v` 由常量 op 定义时它的值（MLIR 的 `m_Constant`）；取整数、bool 等用 [`Const`] 的方法
    pub fn constant_of<'a>(self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<Const> {
        let a = self.constant_ref(ctx, ssa, ssa.value(v).defining_op()?)?;
        Const::of(ctx, a)
    }

    /// 值 `v` 由常量 op 定义、是整数标量时它的值（同 `constant_of(..)` 再 `Const::scalar_int`）；整数字面量直接解析，不分配
    pub fn scalar_int_of(self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<ApInt> {
        let a = self.constant_ref(ctx, ssa, ssa.value(v).defining_op()?)?;
        match ctx.attr_data(a) {
            AttrData::Int { ty: Some(ty), .. } | AttrData::WideInt { ty: Some(ty), .. } => ApInt::of_attr(ctx, a, *ty),
            _ => Const::of(ctx, a)?.scalar_int(ctx),
        }
    }

    /// 同 [`Self::constant_value`]：常量 op 的值就是它的 `value` 属性时（arith / complex.constant、写了值的 ub.poison）
    /// 不转换成结构体；否则用它的折叠算出来
    pub fn constant_ref<'a>(self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Attr> {
        let o = ssa.op(op).data();
        if !ctx.has_trait(o, Traits::CONSTANT_LIKE) || !o.operands().is_empty() {
            return None;
        }
        let h = self.0.row_of(ctx, o)?.fold.as_deref()?;
        if let Some(v) = o.prop_or_attr(ssa.ctx(), "value") {
            return Some(v);
        }
        match h.fold_alone(ssa, op)?[..] {
            [Folded::Attr(a)] => Some(a),
            _ => None,
        }
    }

    /// 常量值 `value`、类型 `ty`、由方言 `dialect` 的 op 折叠而来：做成常量 op 的 (完整 op 名, 状态)
    pub fn materialize<'a>(self, ssa: &StaticSingleAssignment<'_>, dialect: &str, value: Attr, ty: Ty) -> Option<Operation> {
        self.0.constants.all(dialect).iter().find_map(|h| h.state(ssa, value, ty))
    }

    /// 按给定的操作数常量值 `consts` 折叠 `op`，不改 IR（MLIR 的 `Operation::fold(operands, results)` 中不原地改写的部分，
    /// 供 sccp 这类用分析出的常量折叠的 pass）：先用 op 自己的实现，再用 `IsIdempotent`
    pub fn fold_with<'a>(self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, consts: &[Option<Attr>]) -> Option<Vec<Folded>> {
        if let Some(r) = self.handler(ssa, op).and_then(|h| h.fold_with(ssa, op, consts)) {
            return Some(r);
        }
        idempotent(ctx, ssa, op).map(|v| alloc::vec![Folded::Value(v)])
    }

    /// 折叠 `op`：先用 op 自己的实现，再用按 trait 的通用规则
    pub fn fold(self, ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> FoldOutcome {
        if let Some(h) = self.handler(ssa, op) {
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
fn idempotent(ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<ValueId> {
    let o = ssa.op(op).data();
    if !ctx.has_trait(o, Traits::IS_IDEMPOTENT) || ssa.op(op).results().len() != 1 {
        return None;
    }
    match *ssa.op(op).operands() {
        [a, b] if a == b => Some(a),
        [a] => {
            let inner = ssa.value(a).defining_op()?;
            let i = ssa.op(inner).data();
            (i.name() == o.name() && i.same_attrs(o)).then_some(a)
        }
        _ => None,
    }
}

/// `IsCommutative`：把常量操作数稳定地挪到最后；有改动返回 `true`
fn commutative(folds: Folds<'_>, ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> bool {
    if !ctx.has_trait(ssa.op(op).data(), Traits::IS_COMMUTATIVE) {
        return false;
    }
    // 先只看定义 op 有没有 `ConstantLike`（不是的一定不是常量，只查位）：这样的操作数至多一个且在最后时，
    // 不管它算不算常量顺序都不用动（多数情况），不分配，直接返回
    let maybe = |v: ValueId| ssa.value(v).defining_op().is_some_and(|d| ctx.has_trait(ssa.op(d).data(), Traits::CONSTANT_LIKE));
    let (mut seen, mut count) = (false, 0usize);
    if ssa.op(op).operands().iter().all(|&v| {
        let c = maybe(v);
        seen |= c;
        count += usize::from(c);
        c || !seen
    }) && count <= 1
    {
        return false;
    }
    // 常量操作数已经都在最后：不分配，直接返回
    let konst = |v: ValueId| ssa.value(v).defining_op().is_some_and(|d| folds.constant_ref(ctx, ssa, d).is_some());
    let mut seen = false;
    if ssa.op(op).operands().iter().all(|&v| {
        let c = konst(v);
        seen |= c;
        c || !seen
    }) {
        return false;
    }
    // 稳定地把常量挪到最后：非常量按原先后，再接常量；操作数不多时放在栈上，不分配
    let n = ssa.op(op).operands().len();
    if n <= SMALL {
        let mut vs = [ssa.op(op).operands()[0]; SMALL];
        vs[..n].copy_from_slice(ssa.op(op).operands());
        let mut is_const = [false; SMALL];
        for i in 0..n {
            is_const[i] = konst(vs[i]);
        }
        let mut order = vs;
        let mut k = 0;
        for c in [false, true] {
            for i in (0..n).filter(|&i| is_const[i] == c) {
                order[k] = vs[i];
                k += 1;
            }
        }
        if order[..n] == vs[..n] {
            return false;
        }
        for (i, &v) in order[..n].iter().enumerate() {
            ssa.op_mut(op).set_operand(i, v);
        }
        return true;
    }
    let vs = ssa.op(op).operands().to_vec();
    let is_const: Vec<bool> = vs.iter().map(|&v| konst(v)).collect();
    let mut order: Vec<usize> = (0..vs.len()).collect();
    order.sort_by_key(|&i| is_const[i]);
    if order.iter().enumerate().all(|(i, &j)| i == j) {
        return false;
    }
    for (i, j) in order.into_iter().enumerate() {
        ssa.op_mut(op).set_operand(i, vs[j]);
    }
    true
}
