//! 行为"整数范围"：整数（及整数的向量 / 张量，按元素）值的取值范围（MLIR 的 `ConstantIntRanges`、
//! `InferIntRangeInterface` 与 `IntegerRangeAnalysis`）。
//!
//! - [`ConstantIntRanges`]：同时记无符号与有符号的上下界（闭区间），`index` 按 64 位存；
//! - [`InferIntRange`]：按具体 op 实现，由操作数的范围推出结果的范围（arith、index 方言，`memref.dim` / `tensor.dim`，
//!   nvvm 读特殊寄存器）；
//!
//! 求解在分析层：[`IntRanges`](crate::analysis::IntRanges)。

mod arith;
mod index;
mod llvm;
mod nvvm;
mod infer;

pub use infer::CmpPred;
mod shaped;

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::marker::PhantomData;

use mlircontext::{Op, OpId, Ty, TypeData, Context};
use mlirformat::ApInt;
use mlircontext::StaticSingleAssignment;

use super::{Entry, Table, Typed};

/// `index` 的存储位宽
const INDEX_MAX_WIDTH: u32 = 64;
/// `index` 可能的最窄位宽（推导 index op 时 32 位、64 位两种都要成立）
const INDEX_MIN_WIDTH: u32 = 32;

/// 整数的取值范围：无符号与有符号的上下界（都是闭区间）
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ConstantIntRanges {
    pub(crate) umin: ApInt,
    pub(crate) umax: ApInt,
    pub(crate) smin: ApInt,
    pub(crate) smax: ApInt,
}

// ApInt 的比较与补充运算

pub(crate) fn ult(a: ApInt, b: ApInt) -> bool {
    a.ucmp(b) == Ordering::Less
}
fn ule(a: ApInt, b: ApInt) -> bool {
    a.ucmp(b) != Ordering::Greater
}
pub(crate) fn ugt(a: ApInt, b: ApInt) -> bool {
    a.ucmp(b) == Ordering::Greater
}
fn uge(a: ApInt, b: ApInt) -> bool {
    a.ucmp(b) != Ordering::Less
}
pub(crate) fn slt(a: ApInt, b: ApInt) -> bool {
    a.scmp(b) == Ordering::Less
}
fn sle(a: ApInt, b: ApInt) -> bool {
    a.scmp(b) != Ordering::Greater
}
pub(crate) fn sgt(a: ApInt, b: ApInt) -> bool {
    a.scmp(b) == Ordering::Greater
}
pub(crate) fn sge(a: ApInt, b: ApInt) -> bool {
    a.scmp(b) != Ordering::Less
}

/// 低 `n` 位为 1
fn low_bits(width: u32, n: u32) -> ApInt {
    if n == 0 { ApInt::zero(width) } else { ApInt::all_ones(width).lshr(width - n.min(width)) }
}

impl ConstantIntRanges {
    /// 无符号下界
    pub fn umin(&self) -> ApInt {
        self.umin
    }

    /// 无符号上界
    pub fn umax(&self) -> ApInt {
        self.umax
    }

    /// 有符号下界
    pub fn smin(&self) -> ApInt {
        self.smin
    }

    /// 有符号上界
    pub fn smax(&self) -> ApInt {
        self.smax
    }

    /// 类型的存储位宽：整数的位宽，`index` 64 位，向量 / 张量看元素；别的类型 0（不推导）
    pub fn storage_width(ctx: &Context, ty: Ty) -> u32 {
        match ctx.ty_data(ctx.elem(ty)) {
            &TypeData::Index => INDEX_MAX_WIDTH,
            TypeData::Integer { width, .. } => *width,
            _ => 0,
        }
    }

    pub fn width(&self) -> u32 {
        self.umin.width
    }

    /// 由有符号上下界给出（无符号界在跨越符号时取整个范围）
    pub fn from_signed(smin: ApInt, smax: ApInt) -> Self {
        let w = smin.width;
        let (umin, umax) = if smin.is_negative() == smax.is_negative() {
            (if ult(smin, smax) { smin } else { smax }, if ugt(smin, smax) { smin } else { smax })
        } else {
            (ApInt::zero(w), ApInt::all_ones(w))
        };
        Self { umin, umax, smin, smax }
    }

    /// 由无符号上下界给出
    pub fn from_unsigned(umin: ApInt, umax: ApInt) -> Self {
        let w = umin.width;
        let (smin, smax) = if umin.is_negative() == umax.is_negative() {
            (if slt(umin, umax) { umin } else { umax }, if sgt(umin, umax) { umin } else { umax })
        } else {
            (ApInt::signed_min(w), ApInt::signed_max(w))
        };
        Self { umin, umax, smin, smax }
    }

    pub fn range(min: ApInt, max: ApInt, signed: bool) -> Self {
        if signed { Self::from_signed(min, max) } else { Self::from_unsigned(min, max) }
    }

    pub fn constant(v: ApInt) -> Self {
        Self { umin: v, umax: v, smin: v, smax: v }
    }

    /// 整个 `width` 位的范围
    pub fn max_range(width: u32) -> Self {
        Self::from_unsigned(ApInt::zero(width), ApInt::all_ones(width))
    }

    /// 并（上游 `rangeUnion`）
    pub fn union(&self, o: &Self) -> Self {
        Self {
            umin: if ult(self.umin, o.umin) { self.umin } else { o.umin },
            umax: if ugt(self.umax, o.umax) { self.umax } else { o.umax },
            smin: if slt(self.smin, o.smin) { self.smin } else { o.smin },
            smax: if sgt(self.smax, o.smax) { self.smax } else { o.smax },
        }
    }

    /// 交
    pub fn intersection(&self, o: &Self) -> Self {
        Self {
            umin: if ugt(self.umin, o.umin) { self.umin } else { o.umin },
            umax: if ult(self.umax, o.umax) { self.umax } else { o.umax },
            smin: if sgt(self.smin, o.smin) { self.smin } else { o.smin },
            smax: if slt(self.smax, o.smax) { self.smax } else { o.smax },
        }
    }

    /// 只有一个值时给出它
    pub fn constant_value(&self) -> Option<ApInt> {
        if self.umin == self.umax {
            return Some(self.umin);
        }
        (self.smin == self.smax).then_some(self.smin)
    }

    /// 有符号下界不为负
    pub fn is_known_nonneg(&self) -> bool {
        !self.smin.is_negative()
    }

    /// 无符号界零扩展、有符号界符号扩展（上游 `extRange`）
    pub fn ext(&self, w: u32) -> Self {
        Self { umin: self.umin.zext(w), umax: self.umax.zext(w), smin: self.smin.sext(w), smax: self.smax.sext(w) }
    }

    pub fn ext_ui(&self, w: u32) -> Self {
        Self::from_unsigned(self.umin.zext(w), self.umax.zext(w))
    }

    pub fn ext_si(&self, w: u32) -> Self {
        Self::from_signed(self.smin.sext(w), self.smax.sext(w))
    }

    /// 位宽变大时扩展、变小时截断（上游 `makeLikeDest`）
    fn resize(&self, w: u32, signed: bool) -> Self {
        match self.width().cmp(&w) {
            Ordering::Less if signed => self.ext_si(w),
            Ordering::Less => self.ext_ui(w),
            Ordering::Greater => self.trunc(w),
            Ordering::Equal => *self,
        }
    }

    /// 截断（上游 `truncRange`）
    pub fn trunc(&self, w: u32) -> Self {
        let roll = self.umin.lshr(w) != self.umax.lshr(w);
        let (umin, umax) = if roll { (ApInt::zero(w), ApInt::all_ones(w)) } else { (self.umin.trunc(w), self.umax.trunc(w)) };
        let lo = self.smin.ashr(w - 1);
        let hi = self.smax.ashr(w - 1);
        let overflow = lo != hi && !(lo.is_all_ones() && (hi.is_all_ones() || hi.is_zero())) && !(lo.is_zero() && hi.is_zero());
        let (smin, smax) = if overflow { (ApInt::signed_min(w), ApInt::signed_max(w)) } else { (self.smin.trunc(w), self.smax.trunc(w)) };
        Self { umin, umax, smin, smax }
    }
}

/// 行为"整数范围"：按具体 op 实现（上游 `InferIntRangeInterface::inferResultRangesFromOptional`）
pub trait InferIntRange<'a>: Op {
    /// 由操作数的范围（`None` 为还不知道，或不是整数）推出各结果的范围（`None` 为不给）
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>>;

    /// 比较 op：结果（i1）为 `truth` 时各操作数不会超出的范围（约束，用时与原范围取交；`None` 为收不紧）。
    /// 条件跳转的边上照它收紧传过去的值（[`ConstantIntRanges::narrow`] 是现成的算法）。缺省不收紧
    fn narrow(&self, _ssa: &StaticSingleAssignment<'_>, _op: OpId, _args: &[Option<ConstantIntRanges>], _truth: bool) -> Vec<Option<ConstantIntRanges>> {
        Vec::new()
    }
}

/// 两操作数比较在条件为 `truth` 时对两边的约束（[`InferIntRange::narrow`] 的通用实现）
fn narrow_cmp(pred: CmpPred, args: &[Option<ConstantIntRanges>], truth: bool) -> Vec<Option<ConstantIntRanges>> {
    let (Some(Some(l)), Some(Some(r))) = (args.first(), args.get(1)) else { return Vec::new() };
    let (a, b) = ConstantIntRanges::narrow(if truth { pred } else { pred.invert() }, l, r);
    vec![a, b]
}

/// 操作数都知道时给出它们（上游 `defaultInferResultRanges` 的前提）
fn all(args: &[Option<ConstantIntRanges>]) -> Option<Vec<ConstantIntRanges>> {
    args.iter().copied().collect()
}

/// 表里的一项
pub(crate) trait Handler: Send + Sync {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, args: &[Option<ConstantIntRanges>]) -> Option<Vec<Option<ConstantIntRanges>>>;
    fn narrow(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, args: &[Option<ConstantIntRanges>], truth: bool) -> Option<Vec<Option<ConstantIntRanges>>>;
}

impl<T: for<'a> InferIntRange<'a>> Handler for Typed<T> {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, args: &[Option<ConstantIntRanges>]) -> Option<Vec<Option<ConstantIntRanges>>> {
        let t = ssa.op(op).get::<T>()?;
        Some(t.infer(ssa, op, args))
    }

    fn narrow(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, args: &[Option<ConstantIntRanges>], truth: bool) -> Option<Vec<Option<ConstantIntRanges>>> {
        let t = ssa.op(op).get::<T>()?;
        Some(t.narrow(ssa, op, args, truth))
    }
}

/// 单结果 op `T` 的一项：推法 `f` 登记时给，不收紧操作数（只有一行推法的 op 用它，不各写一份 [`InferIntRange`]）
struct ByFn<T, F> {
    f: F,
    _o: PhantomData<fn() -> T>,
}

impl<T: Op, F> Handler for ByFn<T, F>
where
    F: Fn(&T, &StaticSingleAssignment<'_>, OpId, &[Option<ConstantIntRanges>]) -> Option<ConstantIntRanges> + Send + Sync,
{
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, args: &[Option<ConstantIntRanges>]) -> Option<Vec<Option<ConstantIntRanges>>> {
        let t = ssa.op(op).get::<T>()?;
        Some(vec![(self.f)(&t, ssa, op, args)])
    }

    fn narrow(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>], _: bool) -> Option<Vec<Option<ConstantIntRanges>>> {
        Some(Vec::new())
    }
}

/// 登记单结果 op `T` 的推法 `f`
fn by_fn<T: Op + 'static>(
    t: &mut Table<dyn Handler>,
    f: impl Fn(&T, &StaticSingleAssignment<'_>, OpId, &[Option<ConstantIntRanges>]) -> Option<ConstantIntRanges> + Send + Sync + 'static,
) {
    t.push(Typed::<T>::name(), Box::new(ByFn { f, _o: PhantomData }));
}

/// 登记 op `T`：操作数的范围都知道时由 `f` 推出结果的（上游 `defaultInferResultRanges` 一类）
fn by_args<T: Op + 'static>(t: &mut Table<dyn Handler>, f: impl Fn(&T, &[ConstantIntRanges]) -> ConstantIntRanges + Send + Sync + 'static) {
    by_fn(t, move |o, _, _, args| Some(f(o, &all(args)?)));
}

/// 登记位宽转换 op `T`：`f` 把唯一的操作数的范围转到结果的位宽
fn by_cast<T: Op + 'static>(t: &mut Table<dyn Handler>, f: impl Fn(&ConstantIntRanges, u32) -> ConstantIntRanges + Send + Sync + 'static) {
    by_fn(t, move |_: &T, ssa, op, args| args[0].map(|r| f(&r, result_width(ssa, op))));
}

/// `op` 的结果的存储位宽（[`ConstantIntRanges::storage_width`]）
fn result_width(ssa: &StaticSingleAssignment<'_>, op: OpId) -> u32 {
    ConstantIntRanges::storage_width(ssa.ctx(), ssa.value(ssa.op(op).results()[0]).ty())
}

impl<T: for<'a> InferIntRange<'a> + 'static> Entry<T> for dyn Handler {
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

/// "整数范围"的注册表
#[derive(Default)]
pub struct IntRangeTable {
    table: Table<dyn Handler>,
    /// 方言登记的、按整数推导的类型（类型名 → 位宽），如 `calvx.ptr` 按 32 位
    widths: Vec<(&'static str, u32)>,
    /// 条件跳转的边上按比较收紧（[`Self::narrow_edges`]）；上游没有这一步，缺省关，上游 pass 的结果同 mlir-opt
    edges: bool,
}

impl IntRangeTable {
    /// 空表
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记了上游方言实现的表
    pub fn upstream() -> Self {
        let mut t = Self::default();
        arith::register(&mut t.table);
        index::register(&mut t.table);
        nvvm::register(&mut t.table);
        llvm::register(&mut t.table);
        shaped::register(&mut t.table);
        t
    }

    /// 登记 op `T` 的推导（同名的旧登记被替换）
    pub fn add<T: for<'a> InferIntRange<'a> + 'static>(&mut self) -> &mut Self {
        self.table.add::<T>();
        self
    }

    /// 打开条件跳转边上的收紧：走 `cond_br` 的某条边时，按条件的比较收紧传过去的值（类似 LLVM 的 LVI），
    /// 加宽只在块参数与带 region 的 op 的结果上做、先加宽到收紧的界。摊平成 CFG 的循环（不再有 `scf.for`）靠它收住归纳变量
    pub fn narrow_edges(&mut self) -> &mut Self {
        self.edges = true;
        self
    }

    /// 方言类型 `name`（如 `calvx.ptr`）按 `width` 位整数推导范围（指针按地址算）
    pub fn add_width(&mut self, name: &'static str, width: u32) -> &mut Self {
        self.widths.retain(|(n, _)| *n != name);
        self.widths.push((name, width));
        self
    }

    /// 推导用的位宽：内建的（[`ConstantIntRanges::storage_width`]），或方言登记的；不推导为 0
    pub fn width(&self, ctx: &Context, ty: Ty) -> u32 {
        match ctx.ty_data(ty) {
            TypeData::Extended { name, .. } => self.widths.iter().find(|(n, _)| *n == ctx.sym_str(*name)).map_or(0, |&(_, w)| w),
            _ => ConstantIntRanges::storage_width(ctx, ty),
        }
    }

    /// 边上按比较收紧开着
    pub(crate) fn narrows_edges(&self) -> bool {
        self.edges
    }

    pub(crate) fn infer(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, args: &[Option<ConstantIntRanges>]) -> Option<Vec<Option<ConstantIntRanges>>> {
        self.table.handler(ssa, op)?.infer(ssa, op, args)
    }

    pub(crate) fn narrow(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, args: &[Option<ConstantIntRanges>], truth: bool) -> Option<Vec<Option<ConstantIntRanges>>> {
        self.table.handler(ssa, op)?.narrow(ssa, op, args, truth)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trunc_and_union() {
        let r = ConstantIntRanges::from_unsigned(ApInt::new(64, 0), ApInt::new(64, 0x1_0000_0000));
        let t = r.trunc(32);
        assert_eq!(t, ConstantIntRanges::max_range(32));
        let a = ConstantIntRanges::constant(ApInt::new(8, 3));
        let b = ConstantIntRanges::constant(ApInt::new(8, -2));
        let u = a.union(&b);
        assert_eq!((u.smin, u.smax), (ApInt::new(8, -2), ApInt::new(8, 3)));
        assert_eq!((u.umin, u.umax), (ApInt::new(8, 3), ApInt::new(8, -2)));
    }
}
