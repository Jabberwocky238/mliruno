//! 浮点数学的 [`Select`]：平方根、舍入到整数（`floor` / `ceil` / `trunc` / `roundeven`）、IEEE 754-2019 的最小 / 最大
//! （`minimum` / `maximum`：有 NaN 得 NaN，-0 小于 +0）。
//!
//! 目标有对应指令时由 [`FISel::fround`](super::FISel::fround)、[`FISel::fminimum`](super::FISel::fminimum) 给；没有的
//! （x86 的 SSE2、riscv 不带 Zfa）在这里用基本指令展开，写一次。

use alloc::string::String;

use mlircontext::{OpId, ValueId};
use mlirformat::dialects::llvm::{self, FCmpPredicate};

use super::float::fcmp_value;
use super::{FBin, FpWidth, ISel, ISelTarget, Ret, Select, SelectRule};
use crate::RuleTable;

/// 舍入到整数的方向
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FRound {
    /// 向负无穷
    Floor,
    /// 向正无穷
    Ceil,
    /// 向零
    Trunc,
    /// 最近，正中间取偶
    Even,
}

impl FRound {
    /// C 库里的 `f64` 版本（`f32` 的加 `f`）
    fn libm(self) -> &'static str {
        match self {
            Self::Floor => "floor",
            Self::Ceil => "ceil",
            Self::Trunc => "trunc",
            Self::Even => "roundeven",
        }
    }
}

impl FpWidth {
    fn bits(self) -> u32 {
        match self {
            Self::F32 => 32,
            Self::F64 => 64,
        }
    }

    /// `v`（在 `f32` 里准确）的位
    fn bits_of(self, v: f32) -> i64 {
        match self {
            Self::F32 => i64::from(v.to_bits()),
            Self::F64 => f64::from(v).to_bits().cast_signed(),
        }
    }

    /// 绝对值不小于它的都是整数：`f32` 为 2^23，`f64` 为 2^52
    fn integral_from(self) -> i64 {
        self.bits_of(match self {
            Self::F32 => 8_388_608.0,
            Self::F64 => 4_503_599_627_370_496.0,
        })
    }
}

/// 舍入到整数。绝对值够大的已是整数，与 NaN 一起加 0 送出（把会发信号的 NaN 变成安静的）；其余的算出来后补上原来的符号
/// （-0.5 向上得 -0）
fn round<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, k: FRound, fw: FpWidth, x: ValueId) -> ValueId {
    let w = fw.bits();
    let bits = e.fp_to_gp(fw, x);
    let sign = e.lshr(bits, (w - 1) as u8);
    let sign = e.shl(sign, (w - 1) as u8);
    // 移掉符号位（与更高的无关位）比较：NaN 的位也比界大
    let up = (E::XLEN - w + 1) as u8;
    let bound = e.li(fw.integral_from() << up);
    let magnitude = e.shl(bits, up);
    let flags = e.cmp(magnitude, bound);
    let small = e.setcc(flags, E::LO);
    let whole = if k == FRound::Even {
        // 加上再减去同号的 2^52，由加法的舍入完成
        let bound = e.li(fw.integral_from());
        let bound = e.or(bound, sign);
        let bound = e.gp_to_fp(fw, bound);
        let up = e.fbin(FBin::Add, fw, x, bound);
        e.fbin(FBin::Sub, fw, up, bound)
    } else {
        let i = e.fp_to_int(fw, true, w, x);
        let i = if w < E::XLEN { e.sext(i, w) } else { i };
        let t = e.int_to_fp(fw, true, w, i);
        // 向零舍入的与 `x` 比：过了头就差 1
        let past = match k {
            FRound::Floor => Some((FCmpPredicate::Ogt, -1.0)),
            FRound::Ceil => Some((FCmpPredicate::Olt, 1.0)),
            FRound::Trunc | FRound::Even => None,
        };
        match past {
            Some((p, by)) => {
                let past = fcmp_value(e, p, fw, t, x);
                let by = e.fbits(fw, fw.bits_of(by));
                let next = e.fbin(FBin::Add, fw, t, by);
                e.fselect(fw, past, next, t)
            }
            None => t,
        }
    };
    let whole = e.fp_to_gp(fw, whole);
    let whole = e.or(whole, sign);
    let whole = e.gp_to_fp(fw, whole);
    let zero = e.fbits(fw, 0);
    let same = e.fbin(FBin::Add, fw, x, zero);
    e.fselect(fw, small, whole, same)
}

/// 最小（`max` 为最大）：小的一边；相等时按位或（最大为按位与），两个 0 里取对符号；有 NaN 时取和
fn minimum<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, max: bool, fw: FpWidth, a: ValueId, b: ValueId) -> ValueId {
    let first = fcmp_value(e, if max { FCmpPredicate::Ogt } else { FCmpPredicate::Olt }, fw, a, b);
    let v = e.fselect(fw, first, a, b);
    let (x, y) = (e.fp_to_gp(fw, a), e.fp_to_gp(fw, b));
    let both = if max { e.and(x, y) } else { e.or(x, y) };
    let both = e.gp_to_fp(fw, both);
    let equal = fcmp_value(e, FCmpPredicate::Oeq, fw, a, b);
    let v = e.fselect(fw, equal, both, v);
    let nan = e.fbin(FBin::Add, fw, a, b);
    let unordered = fcmp_value(e, FCmpPredicate::Uno, fw, a, b);
    e.fselect(fw, unordered, nan, v)
}

fn select_round<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, k: FRound, x: ValueId) -> bool {
    let Some(fw) = FpWidth::of(e.rw().ssa().value(x).ty()) else { return false };
    let Some(a) = e.get(x) else { return false };
    let v = if let Some(v) = e.fround(k, fw, a) {
        v
    } else if fw.bits() <= E::XLEN {
        round(e, k, fw, a)
    } else {
        // 位放不进一个通用寄存器（RV32 的 `f64`）：调 C 库
        let (name, ret) = match fw {
            FpWidth::F64 => (String::from(k.libm()), Ret::F64),
            FpWidth::F32 => (alloc::format!("{}f", k.libm()), Ret::F32),
        };
        let Some(v) = e.libcall(name, &[x], &[ret]) else { return false };
        e.replace(op, &v);
        return true;
    };
    e.replace(op, &[v]);
    true
}

fn select_minimum<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, max: bool, a: ValueId, b: ValueId) -> bool {
    let Some(fw) = FpWidth::of(e.rw().ssa().value(a).ty()) else { return false };
    let (Some(a), Some(b)) = (e.get(a), e.get(b)) else { return false };
    let v = match e.fminimum(max, fw, a, b) {
        Some(v) => v,
        None => minimum(e, max, fw, a, b),
    };
    e.replace(op, &[v]);
    true
}

impl<'a> Select<'a> for llvm::SqrtOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let Some(fw) = FpWidth::of(e.rw().ssa().value(self.in_).ty()) else { return false };
        let Some(a) = e.get(self.in_) else { return false };
        let v = e.fsqrt(fw, a);
        e.replace(op, &[v]);
        true
    }
}

impl<'a> Select<'a> for llvm::FFloorOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        select_round(e, op, FRound::Floor, self.in_)
    }
}

impl<'a> Select<'a> for llvm::FCeilOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        select_round(e, op, FRound::Ceil, self.in_)
    }
}

impl<'a> Select<'a> for llvm::FTruncOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        select_round(e, op, FRound::Trunc, self.in_)
    }
}

impl<'a> Select<'a> for llvm::RoundEvenOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        select_round(e, op, FRound::Even, self.in_)
    }
}

impl<'a> Select<'a> for llvm::MinimumOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        select_minimum(e, op, false, self.a, self.b)
    }
}

impl<'a> Select<'a> for llvm::MaximumOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        select_minimum(e, op, true, self.a, self.b)
    }
}

/// 登记本文件的规则
pub(super) fn register<T: ISelTarget>(t: &mut RuleTable, target: T) {
    t.add(SelectRule::<T, llvm::SqrtOp>::new(target));
    t.add(SelectRule::<T, llvm::FFloorOp>::new(target)).add(SelectRule::<T, llvm::FCeilOp>::new(target));
    t.add(SelectRule::<T, llvm::FTruncOp>::new(target)).add(SelectRule::<T, llvm::RoundEvenOp>::new(target));
    t.add(SelectRule::<T, llvm::MinimumOp>::new(target)).add(SelectRule::<T, llvm::MaximumOp>::new(target));
}
