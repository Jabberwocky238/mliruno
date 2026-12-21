//! 进位标志：`adds` / `subs` 同时给结果与 NZCV（公共规则另比一次求进位）。
//!
//! - `i128` 加减：`adds` + `adc`、`subs` + `sbc`（同 LLVM 的 `UADDO` / `ADDCARRY`）；高半已知为 0 的一边用零寄存器。
//! - 32 / 64 位无符号饱和加减：`adds` + `csinv … hs`、`subs` + `csel zr … lo`。

use crate::behaviors::{hi_zero, wide_result, ISelExp};
use mlircontext::{OpId, ValueId};
use mlirformat::dialects::llvm::{self, ICmpPredicate};

use crate::behaviors::ISel;
use super::emit::{Emit, Width};
use crate::{Rewriter, Rule, RuleTable};

/// 公共选指令辅助函数的目标参数
type A64<'r, 's, 'a> = Emit<'r, 's, 'a>;

/// `i128` 的 `a + b`（`sub` 为减）：替换 `op`；不是 `i128` 时 `false`、不改 IR
fn wide_add_sub(rw: &mut Rewriter<'_, '_>, op: OpId, x: ISelExp, a: ValueId, b: ValueId, sub: bool) -> bool {
    if !wide_result::<A64>(rw, op) {
        return false;
    }
    // 高半已知为 0 的一边不加（ryu mul_shift_64 的 `(b0 >> 64) + b2`）
    let (za, zb) = (hi_zero::<A64>(rw, a), hi_zero::<A64>(rw, b));
    let mut e = Emit::new(rw, op, x);
    let (Some((a0, a1)), Some((b0, b1))) = (e.pair(a), e.pair(b)) else { return false };
    let (lo, hi) = e.add_carry((a0, (!za).then_some(a1)), (b0, (!zb).then_some(b1)), sub);
    e.replace_many(op, &[lo, hi]);
    true
}

struct WideAdd {
    x: ISelExp,
}

impl<'a> Rule<'a> for WideAdd {
    type Root = llvm::AddOp;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::AddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_add_sub(rw, op, self.x, r.lhs, r.rhs, false)
    }
}

struct WideSub {
    x: ISelExp,
}

impl<'a> Rule<'a> for WideSub {
    type Root = llvm::SubOp;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::SubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        wide_add_sub(rw, op, self.x, r.lhs, r.rhs, true)
    }
}

/// 整宽的无符号饱和加减：加溢出（`hs`）取全 1，减借位（`lo`）取 0
fn sat<W: Width>(e: &mut Emit<'_, '_, '_, W>, x: ValueId, y: ValueId, add: bool) -> ValueId {
    let (s, f) = e.add_flags(x, y, !add);
    if add {
        let ones = e.li(-1);
        e.select(f, A64::cc(ICmpPredicate::Uge), ones, s)
    } else {
        let z = e.zero();
        e.select(f, A64::cc(ICmpPredicate::Ult), z, s)
    }
}

/// 32 / 64 位的无符号饱和加减（`add` 为加）：替换 `op`；别的宽度（更窄的在 64 位里算再夹、`i128`）交给公共规则
fn usat(rw: &mut Rewriter<'_, '_>, op: OpId, x: ISelExp, a: ValueId, b: ValueId, add: bool) -> bool {
    let w = A64::width_of(rw.ssa().value(a).ty());
    if !matches!(w, Some(32 | 64)) || wide_result::<A64>(rw, op) {
        return false;
    }
    let mut e = Emit::new(rw, op, x);
    let (Some(xv), Some(yv)) = (e.get(a), e.get(b)) else { return false };
    let r = if w == Some(32) { sat(&mut e.w32(), xv, yv, add) } else { sat(&mut e, xv, yv, add) };
    e.replace(op, &[r]);
    true
}

struct UAddSat {
    x: ISelExp,
}

impl<'a> Rule<'a> for UAddSat {
    type Root = llvm::UAddSat;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::UAddSat, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        usat(rw, op, self.x, r.a, r.b, true)
    }
}

struct USubSat {
    x: ISelExp,
}

impl<'a> Rule<'a> for USubSat {
    type Root = llvm::USubSat;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::USubSat, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        usat(rw, op, self.x, r.a, r.b, false)
    }
}

pub(super) fn register(t: &mut RuleTable, x: ISelExp) {
    t.add(WideAdd { x }).add(WideSub { x }).add(UAddSat { x }).add(USubSat { x });
}
