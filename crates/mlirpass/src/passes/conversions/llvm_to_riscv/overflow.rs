//! 带溢出标志的整数运算（`llvm.intr.{s,u}{add,sub,mul}.with.overflow`）的选指令规则。不是 pass。
//!
//! 结果是结构体 `{iN, i1}`，只认结果都被 `extractvalue` 取字段的：`[0]` 换成回绕后的值，`[1]` 换成溢出标志（0 / 1）。
//! 值都符号扩展到 XLEN（见 `emit.rs`），比 XLEN 窄时运算在 XLEN 上不会溢出，标志看结果截回 N 位后变没变；
//! 与 XLEN 等宽时：
//! - 无符号加：和 < 加数；无符号减：被减数 < 减数（符号扩展不改变无符号的大小关系，窄的也这样算）；
//! - 有符号加 / 减：`(和 < a) != (b < 0)` / `(差 < a) != (0 < b)`；
//! - 乘：高半（`mulhu` / `mulh`）不是 0 / 不是低半的符号位。
//!
//! 两倍 XLEN 宽的有符号乘同 llc 调 compiler-rt 的 `__mulodi4` / `__muloti4`（溢出标志经帧里的一个 `int` 槽传回）；
//! 两倍 XLEN 宽的加减按一对寄存器的进位链算；无符号乘不做。

use mlirformat::Const;
use crate::passes::RvXlen;
use mlircontext::{OpId, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::dialects::riscv;

use alloc::format;
use alloc::vec;

use crate::passes::conversions::Cast;
use mlirformat::dialects::riscv::RiscvPsabi;
use super::ctrl::call;
use super::emit::{Class, Emit, wide};
use super::mem::frame_object;
use crate::{Rewriter, Rule, RuleTable};

/// 运算
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ovf {
    SAdd,
    UAdd,
    SSub,
    USub,
    SMul,
    UMul,
}

/// 带溢出标志的运算：转换并替换 `op`（以及取它字段的各 `extractvalue`）
fn with_overflow<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, k: Ovf, lhs: ValueId, rhs: ValueId) -> bool {
    let ctx = rw.ctx();
    let xlen = X::BITS;
    if wide::<X>(ctx, rw.ssa().value(lhs).ty()).is_some() && !matches!(k, Ovf::SMul | Ovf::UMul) {
        return with_overflow_wide::<X>(rw, op, k, lhs, rhs);
    }
    let Some(w) = Class::of_xlen::<X>(ctx, rw.ssa().value(lhs).ty()).and_then(Class::width) else { return false };
    if w == 1 {
        return false;
    }
    let res = rw.ssa().op(op).results()[0];
    let users: alloc::vec::Vec<OpId> = rw.ssa().value(res).uses().iter().map(|u| u.op).collect();
    if !users.iter().all(|&u| rw.ssa().op(u).is::<llvm::ExtractValueOp>()) {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
    let (Some(a), Some(b)) = (e.get(ctx, lhs), e.get(ctx, rhs)) else { return false };
    let narrow = w < xlen;
    let (v, flag) = match k {
        Ovf::UAdd if narrow => {
            let (za, zb) = (e.zext(a, w), e.zext(b, w));
            let t = e.add(za, zb);
            (e.sext(t, w), e.srli(t, w as u8))
        }
        Ovf::UAdd => {
            let s = e.add(a, b);
            (s, e.sltu(s, a))
        }
        Ovf::USub => {
            let d = e.sub(a, b);
            (e.sext(d, w), e.sltu(a, b))
        }
        Ovf::SAdd | Ovf::SSub if narrow => {
            let t = if k == Ovf::SAdd { e.add(a, b) } else { e.sub(a, b) };
            let s = e.sext(t, w);
            let d = e.xor(s, t);
            (s, e.snez(ctx, d))
        }
        Ovf::SAdd => {
            let s = e.add(a, b);
            let x = e.slt(s, a);
            let z = e.zero(ctx);
            let y = e.slt(b, z);
            (s, e.xor(x, y))
        }
        Ovf::SSub => {
            let d = e.sub(a, b);
            let x = e.slt(d, a);
            let z = e.zero(ctx);
            let y = e.slt(z, b);
            (d, e.xor(x, y))
        }
        Ovf::UMul if 2 * w <= xlen => {
            let (za, zb) = (e.zext(a, w), e.zext(b, w));
            let p = e.mul(za, zb);
            let h = e.srli(p, w as u8);
            (e.sext(p, w), e.snez(ctx, h))
        }
        Ovf::SMul if 2 * w <= xlen => {
            let p = e.mul(a, b);
            let s = e.sext(p, w);
            let d = e.xor(s, p);
            (s, e.snez(ctx, d))
        }
        // 比 XLEN 的一半宽、比 XLEN 窄：乘积放不进寄存器，不做
        Ovf::UMul | Ovf::SMul if narrow => return false,
        Ovf::UMul => {
            let lo = e.mul(a, b);
            let h = e.mulhu(a, b);
            (lo, e.snez(ctx, h))
        }
        Ovf::SMul => {
            let lo = e.mul(a, b);
            let h = e.v(&riscv::Mulh { rs1: a, rs2: b, ..Default::default() });
            let s = e.srai(lo, (xlen - 1) as u8);
            let d = e.xor(h, s);
            (lo, e.snez(ctx, d))
        }
    };
    for u in users {
        let Some(x) = e.rw.ssa().op(u).get::<llvm::ExtractValueOp>() else { continue };
        match Const::ints_of(ctx, x.position).as_deref() {
            Some([0]) => Cast::replace(e.rw, u, &[v]),
            Some([1]) => Cast::replace(e.rw, u, &[flag]),
            _ => {}
        }
    }
    if !e.rw.ssa().value(res).has_uses() {
        e.rw.erase(op);
    }
    true
}

/// 两倍 XLEN 宽的加减：一对寄存器上的进位 / 借位链；无符号的标志是最高半的进位 / 借位，有符号的看结果高半的符号位
/// （加：`(a ^ r) & (b ^ r)`；减：`(a ^ b) & (a ^ r)`）
fn with_overflow_wide<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, k: Ovf, lhs: ValueId, rhs: ValueId) -> bool {
    let ctx = rw.ctx();
    let xlen = X::BITS;
    let res = rw.ssa().op(op).results()[0];
    let users: alloc::vec::Vec<OpId> = rw.ssa().value(res).uses().iter().map(|u| u.op).collect();
    if !users.iter().all(|&u| rw.ssa().op(u).is::<llvm::ExtractValueOp>()) {
        return false;
    }
    let mut e = Emit::<X>::new(rw, op);
    let (Some((a0, a1)), Some((b0, b1))) = (e.pair(ctx, lhs), e.pair(ctx, rhs)) else { return false };
    let add = matches!(k, Ovf::SAdd | Ovf::UAdd);
    let (lo, hi, carry) = if add {
        let lo = e.add(a0, b0);
        let c = e.sltu(lo, a0);
        let t = e.add(a1, b1);
        let c1 = e.sltu(t, a1);
        let hi = e.add(t, c);
        let c2 = e.sltu(hi, t);
        (lo, hi, e.or(c1, c2))
    } else {
        let lo = e.sub(a0, b0);
        let bw = e.sltu(a0, b0);
        let t = e.sub(a1, b1);
        let b1o = e.sltu(a1, b1);
        let hi = e.sub(t, bw);
        let b2 = e.sltu(t, bw);
        (lo, hi, e.or(b1o, b2))
    };
    let flag = match k {
        Ovf::UAdd | Ovf::USub => carry,
        _ => {
            let (x, y) = if add { (e.xor(a1, hi), e.xor(b1, hi)) } else { (e.xor(a1, b1), e.xor(a1, hi)) };
            let z = e.and(x, y);
            e.srli(z, (xlen - 1) as u8)
        }
    };
    for u in users {
        let Some(x) = e.rw.ssa().op(u).get::<llvm::ExtractValueOp>() else { continue };
        match Const::ints_of(ctx, x.position).as_deref() {
            Some([0]) => Cast::replace_many(e.rw, u, &[lo, hi]),
            Some([1]) => Cast::replace(e.rw, u, &[flag]),
            _ => {}
        }
    }
    if !e.rw.ssa().value(res).has_uses() {
        e.rw.erase(op);
    }
    true
}

/// 两倍 XLEN 宽的有符号乘：`__mulo{di,ti}4(a, b, &flag)`
struct SMulWide<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for SMulWide<X> {
    type Root = llvm::SMulWithOverflowOp;

    fn rewrite(&self, r: &llvm::SMulWithOverflowOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let xlen = X::BITS;
        let ty = rw.ty_of(r.operand0);
        if wide::<X>(ctx, ty).is_none() {
            return false;
        }
        let res = rw.ssa().op(op).results()[0];
        let users: alloc::vec::Vec<OpId> = rw.ssa().value(res).uses().iter().map(|u| u.op).collect();
        if !users.iter().all(|&u| rw.ssa().op(u).is::<llvm::ExtractValueOp>()) {
            return false;
        }
        let slot = {
            let mut e = Emit::<X>::new(rw, op);
            let mut off = 0;
            frame_object(ctx, &mut e, &mut off, 4, 4)
        };
        // `__mulodi4`（RV32 的 i64）/ `__muloti4`（RV64 的 i128）：后缀首字母
        let name = format!("__mulo{}i4", &X::PAIR_SUFFIX[..1]);
        let Some(v) = call(rw, op, self.cc, Ok(name), &[r.operand0, r.operand1, slot], usize::MAX, &[vec![Class::X(xlen), Class::X(xlen)]]) else { return false };
        let flag = {
            let mut e = Emit::<X>::new(rw, op);
            e.v(&riscv::Lw { rs1: slot, offset: riscv::Lo12::Imm(0), ..Default::default() })
        };
        for u in users {
            let Some(x) = rw.ssa().op(u).get::<llvm::ExtractValueOp>() else { continue };
            match Const::ints_of(ctx, x.position).as_deref() {
                Some([0]) => Cast::replace_many(rw, u, &v),
                Some([1]) => Cast::replace(rw, u, &[flag]),
                _ => {}
            }
        }
        if !rw.ssa().value(res).has_uses() {
            rw.erase(op);
        }
        true
    }
}

/// llvm.intr.sadd.with.overflow
struct SAdd<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for SAdd<X> {
    type Root = llvm::SAddWithOverflowOp;

    fn rewrite(&self, r: &llvm::SAddWithOverflowOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        with_overflow::<X>(rw, op, Ovf::SAdd, r.operand0, r.operand1)
    }
}

/// llvm.intr.uadd.with.overflow
struct UAdd<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for UAdd<X> {
    type Root = llvm::UAddWithOverflowOp;

    fn rewrite(&self, r: &llvm::UAddWithOverflowOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        with_overflow::<X>(rw, op, Ovf::UAdd, r.operand0, r.operand1)
    }
}

/// llvm.intr.ssub.with.overflow
struct SSub<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for SSub<X> {
    type Root = llvm::SSubWithOverflowOp;

    fn rewrite(&self, r: &llvm::SSubWithOverflowOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        with_overflow::<X>(rw, op, Ovf::SSub, r.operand0, r.operand1)
    }
}

/// llvm.intr.usub.with.overflow
struct USub<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for USub<X> {
    type Root = llvm::USubWithOverflowOp;

    fn rewrite(&self, r: &llvm::USubWithOverflowOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        with_overflow::<X>(rw, op, Ovf::USub, r.operand0, r.operand1)
    }
}

/// llvm.intr.smul.with.overflow
struct SMul<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for SMul<X> {
    type Root = llvm::SMulWithOverflowOp;

    fn rewrite(&self, r: &llvm::SMulWithOverflowOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        with_overflow::<X>(rw, op, Ovf::SMul, r.operand0, r.operand1)
    }
}

/// llvm.intr.umul.with.overflow
struct UMul<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for UMul<X> {
    type Root = llvm::UMulWithOverflowOp;

    fn rewrite(&self, r: &llvm::UMulWithOverflowOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        with_overflow::<X>(rw, op, Ovf::UMul, r.operand0, r.operand1)
    }
}

/// 登记本文件的规则
pub(super) fn register<X: RvXlen>(t: &mut RuleTable, cc: RiscvPsabi<X>) {
    t.add(SMulWide { cc });
    t.add(SAdd::<X> { _x: core::marker::PhantomData }).add(UAdd::<X> { _x: core::marker::PhantomData }).add(SSub::<X> { _x: core::marker::PhantomData }).add(USub::<X> { _x: core::marker::PhantomData }).add(SMul::<X> { _x: core::marker::PhantomData }).add(UMul::<X> { _x: core::marker::PhantomData });
}
