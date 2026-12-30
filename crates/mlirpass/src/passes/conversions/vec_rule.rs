//! aarch64（NEON）与 x86-64（SSE2）128 位向量选指令共用的部分：规则的骨架、按道读类型与常量，以及两边做法相同的规则。
//! 不是 pass。出什么指令由各目标的 `vec.rs` 定（[`VecSelect`]、[`VecTarget`]）。

use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::{Attr, AttrData, Context, Op, OpId, StaticSingleAssignment, Ty, ValueId};
use mlirformat::Const;
use mlirformat::dialects::llvm;

use super::Cast;
use super::reg_class::{Class, is_mask};
use crate::behaviors::{ISel as _, ISelTarget};
use crate::{RuleRewriter, Rule, RuleTable};

/// 一族根 op（只差运算的种类）共用的选法，值就是种类
pub(super) trait VecSelect: Copy + Send + Sync {
    /// 根 op 的全部操作数
    type Args: for<'x> TryFrom<&'x [ValueId]>;
    /// 规则的优先级（[`Rule::BENEFIT`]）
    const BENEFIT: u16 = 1;

    /// 选 `op`：操作数 `args`，结果类型 `res`；做不了返回 `false`、不改 IR
    fn select(self, rw: &mut RuleRewriter<'_, '_>, op: OpId, args: Self::Args, res: Ty) -> bool;
}

/// 根是 llvm op `O`、按种类 `k` 选的规则
pub(super) struct VecRule<O, K> {
    k: K,
    _root: PhantomData<fn() -> O>,
}

impl<O, K> VecRule<O, K> {
    pub(super) const fn new(k: K) -> Self {
        Self { k, _root: PhantomData }
    }
}

impl<'a, O: Op, K: VecSelect> Rule<'a> for VecRule<O, K> {
    type Root = O;
    const BENEFIT: u16 = K::BENEFIT;

    fn rewrite(&self, _: &O, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let o = rw.ssa().op(op);
        let (Ok(args), &[res]) = (K::Args::try_from(o.operands()), o.results()) else { return false };
        let res = rw.ty_of(res);
        self.k.select(rw, op, args, res)
    }
}

/// `llvm.intr.vector.reduce.*` 的种类（`B`：目标的整数二元运算）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Red<B> {
    Int(B),
    MinMax { unsigned: bool, max: bool },
}

/// 登记各归约的规则；`ints` 依次是加、乘、与、或、异或
pub(super) fn register_reduce<B: 'static>(t: &mut RuleTable, ints: [B; 5])
where
    Red<B>: VecSelect,
{
    let [add, mul, and, or, xor] = ints;
    t.add(VecRule::<llvm::VectorReduceAddOp, _>::new(Red::Int(add)))
        .add(VecRule::<llvm::VectorReduceMulOp, _>::new(Red::Int(mul)))
        .add(VecRule::<llvm::VectorReduceAndOp, _>::new(Red::Int(and)))
        .add(VecRule::<llvm::VectorReduceOrOp, _>::new(Red::Int(or)))
        .add(VecRule::<llvm::VectorReduceXorOp, _>::new(Red::Int(xor)))
        .add(VecRule::<llvm::VectorReduceSMaxOp, _>::new(Red::<B>::MinMax { unsigned: false, max: true }))
        .add(VecRule::<llvm::VectorReduceSMinOp, _>::new(Red::<B>::MinMax { unsigned: false, max: false }))
        .add(VecRule::<llvm::VectorReduceUMaxOp, _>::new(Red::<B>::MinMax { unsigned: true, max: true }))
        .add(VecRule::<llvm::VectorReduceUMinOp, _>::new(Red::<B>::MinMax { unsigned: true, max: false }));
}

/// 向量类型的（道宽, 浮点道）；不是 128 位向量为 `None`
pub(super) fn lanes(ctx: &Context, t: Ty) -> Option<(u32, bool)> {
    match Class::of(ctx, t)? {
        Class::V { lane, float, bits: 128 } => Some((lane, float)),
        _ => None,
    }
}

/// 道数
pub(super) const fn count(lane: u32) -> u32 {
    128 / lane
}

/// 短向量的（道宽, 道数）：寄存器低位、不到 128 位的整数向量（SPEC 12.20）；其余为 `None`
pub(super) fn short_lanes(ctx: &Context, t: Ty) -> Option<(u32, u32)> {
    match Class::of(ctx, t)? {
        Class::V { lane, float: false, bits } if bits < 128 && !is_mask(ctx, t) => Some((lane, bits / lane)),
        _ => None,
    }
}

/// 向量的（道宽, 道数）：整向量或短向量（整数、非掩码）
pub(super) fn int_lanes(ctx: &Context, t: Ty) -> Option<(u32, u32)> {
    match lanes(ctx, t) {
        Some((lane, false)) if !is_mask(ctx, t) => Some((lane, count(lane))),
        Some(_) => None,
        None => short_lanes(ctx, t),
    }
}

/// 每道 `lane` 位的各道值（低位在前）拼成 128 位
pub(super) fn pack(lane: u32, vals: &[u128]) -> u128 {
    let m = if lane == 128 { u128::MAX } else { (1u128 << lane) - 1 };
    vals.iter().enumerate().fold(0, |acc, (i, &v)| acc | ((v & m) << (lane * i as u32)))
}

/// 各道都是 `v` 的 128 位
pub(super) fn splat_bits(lane: u32, v: u128) -> u128 {
    pack(lane, &alloc::vec![v; count(lane) as usize])
}

/// 常量 `v` 的各道（按道宽截断的位）；不是常量为 `None`
pub(super) fn const_lanes(ctx: &Context, ssa: &StaticSingleAssignment<'_>, v: ValueId, lane: u32) -> Option<Vec<u128>> {
    let c = ssa.value(v).defining::<llvm::ConstantOp>()?;
    let k = Const::of(ctx, c.value)?;
    (0..count(lane) as usize)
        .map(|i| {
            let s = k.at(i);
            s.int().map(|x| x.bits()).or_else(|| s.float().map(|f| u128::from(f.bits)))
        })
        .collect()
}

/// `shufflevector` 的掩码（`-1` 为不定，取 `None`）
pub(super) fn shuffle_mask(ctx: &Context, a: Attr) -> Option<Vec<Option<u32>>> {
    let AttrData::DenseArray { values, .. } = ctx.attr_data(a) else { return None };
    Some(values.iter().map(|&k| u32::try_from(k).ok()).collect())
}

/// 两边做法相同的规则要的几步，指令由目标出
pub(super) trait VecTarget: ISelTarget {
    /// 128 位常量装进向量寄存器
    fn const128(e: &mut Self::E<'_, '_, '_>, bits: u128) -> ValueId;
    /// 第 `i` 道（道宽 `lane`）取出成标量（按值的约定：整数在通用寄存器里、`mask` 时为 0 / 1，浮点在向量寄存器的第 0 道）
    fn extract(e: &mut Self::E<'_, '_, '_>, v: ValueId, lane: u32, float: bool, mask: bool, i: u32) -> ValueId;
    /// 低位各道从 `from` 位逐级加宽到 `to` 位
    fn widen(e: &mut Self::E<'_, '_, '_>, v: ValueId, from: u32, to: u32, signed: bool) -> Option<ValueId>;
    /// 各道从 `from` 位逐级截到 `to` 位、放进低位
    fn narrow(e: &mut Self::E<'_, '_, '_>, v: ValueId, from: u32, to: u32) -> Option<ValueId>;
}

/// llvm.mlir.constant（向量）
pub(super) struct VConstant<T>(pub(super) T);

impl<'a, T: VecTarget> Rule<'a> for VConstant<T> {
    type Root = llvm::ConstantOp;

    fn rewrite(&self, r: &llvm::ConstantOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some((lane, _)) = lanes(ctx, r.res) else { return false };
        let res = rw.ssa().op(op).results()[0];
        let Some(mut ls) = const_lanes(ctx, rw.ssa(), res, lane) else { return false };
        // `i1` 向量：每道 0 / 1 展开成全 0 / 全 1
        if is_mask(ctx, r.res) {
            ls.iter_mut().for_each(|x| *x = if *x & 1 == 1 { u128::MAX } else { 0 });
        }
        let v = T::const128(&mut self.0.emit(rw, op), pack(lane, &ls));
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// llvm.mlir.zero / poison / undef（向量）：全 0
#[derive(Clone, Copy)]
pub(super) struct VZero<T>(pub(super) T);

impl<T: VecTarget> VecSelect for VZero<T> {
    type Args = [ValueId; 0];

    fn select(self, rw: &mut RuleRewriter<'_, '_>, op: OpId, _: [ValueId; 0], res: Ty) -> bool {
        if lanes(rw.ctx(), res).is_none() {
            return false;
        }
        let v = T::const128(&mut self.0.emit(rw, op), 0);
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// llvm.extractelement（常量下标）
pub(super) struct VExtract<T>(pub(super) T);

impl<'a, T: VecTarget> Rule<'a> for VExtract<T> {
    type Root = llvm::ExtractElementOp;

    fn rewrite(&self, r: &llvm::ExtractElementOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ty = rw.ty_of(r.vector);
        let Some((lane, float)) = lanes(ctx, ty) else { return false };
        let mut e = self.0.emit(rw, op);
        let Some(i) = e.const_int(ctx, r.position).and_then(|i| u32::try_from(i).ok()).filter(|&i| i < count(lane)) else { return false };
        let Some(v) = e.get(r.vector) else { return false };
        let x = T::extract(&mut e, v, lane, float, is_mask(ctx, ty), i);
        Cast::replace(e.rw(), op, &[x]);
        true
    }
}

/// `zext` / `sext`（道数不变、道加宽，源是短向量）
#[derive(Clone, Copy)]
pub(super) struct VExtShort<T> {
    pub(super) target: T,
    pub(super) signed: bool,
}

impl<T: VecTarget> VecSelect for VExtShort<T> {
    type Args = [ValueId; 1];

    fn select(self, rw: &mut RuleRewriter<'_, '_>, op: OpId, [arg]: [ValueId; 1], res: Ty) -> bool {
        let ctx = rw.ctx();
        let from = rw.ty_of(arg);
        let (Some((l, n)), Some((r, m))) = (short_lanes(ctx, from), int_lanes(ctx, res)) else { return false };
        if n != m || r <= l {
            return false;
        }
        let mut e = self.target.emit(rw, op);
        let Some(x) = e.get(arg) else { return false };
        let Some(v) = T::widen(&mut e, x, l, r, self.signed) else { return false };
        Cast::replace(e.rw(), op, &[v]);
        true
    }
}

/// `trunc`（道数不变、道变窄，结果是短向量）
#[derive(Clone, Copy)]
pub(super) struct VTruncShort<T>(pub(super) T);

impl<T: VecTarget> VecSelect for VTruncShort<T> {
    type Args = [ValueId; 1];

    fn select(self, rw: &mut RuleRewriter<'_, '_>, op: OpId, [arg]: [ValueId; 1], res: Ty) -> bool {
        let ctx = rw.ctx();
        let from = rw.ty_of(arg);
        let (Some((l, n)), Some((t, m))) = (int_lanes(ctx, from), short_lanes(ctx, res)) else { return false };
        if n != m || t >= l {
            return false;
        }
        let mut e = self.0.emit(rw, op);
        let Some(x) = e.get(arg) else { return false };
        let Some(v) = T::narrow(&mut e, x, l, t) else { return false };
        Cast::replace(e.rw(), op, &[v]);
        true
    }
}
