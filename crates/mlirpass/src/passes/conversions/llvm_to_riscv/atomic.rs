//! 原子操作的选指令规则（要 A 扩展）。不是 pass。映射同 LLVM 的 RISC-V 后端（psABI 表 A.6）：
//!
//! - `fence`：acquire `fence r,rw`、release `fence rw,w`、acq_rel / seq_cst `fence rw,rw`（没有 `fence.tso` 这条 op，
//!   acq_rel 用更强的那条）；单线程作用域（`atomic_signal_fence`）不出指令。
//! - `atomicrmw`（XLEN 宽的整数与指针；RV64 另有 `i32`）：有对应 AMO 的是一条 `amo<op>.{w,d}`，排序换成 aq / rl 位
//!   （acquire aq、release rl、acq_rel / seq_cst 两个都置）；`sub` 是加负数；`nand` 是 LR/SC 循环。
//! - 比字窄的（`i8` / `i16`）同 LLVM 的掩码做法，对所在的对齐字操作：`and` / `or` / `xor` 是一条 `amo*.w`（`and` 的掩码外
//!   补 1）；其余是 LR/SC 循环，只改掩码内的位（`max` / `min` 把字段取出来比，不用分支选）。结果右移回来再按约定扩展。
//! - `cmpxchg`：LR/SC 循环，取到的（窄的取掩码内的）与期望值不等就跳出；结果是 {旧值, 相等}，拼成聚合（见 `agg.rs`）。
//! - LR/SC 循环的排序同 LLVM：`lr` 带 aq（seq_cst 再带 rl），`sc` 带 rl。浮点的 `atomicrmw` 不做。
//! - 原子读写见 `mem.rs`（普通读写前后加屏障）。

use crate::passes::RvXlen;
use alloc::vec::Vec;

use mlircontext::{Attribute, IntoStatic, OpId, ValueId};
use mlirformat::At;
use mlirformat::dialects::llvm::{self, AtomicBinOp, AtomicOrdering};
use mlirformat::dialects::riscv::{self, Gpr};

use super::super::Cast;
use super::agg;
use super::emit::{Class, Emit, RV32};
use crate::{Rewriter, Rule, RuleTable};

/// 单线程作用域
fn single_thread(scope: Option<&Attribute<'_>>) -> bool {
    matches!(scope, Some(Attribute::Str { lit, .. }) if &**lit == "singlethread")
}

/// 排序对应的（aq，rl）
const fn bits(o: AtomicOrdering) -> (bool, bool) {
    match o {
        AtomicOrdering::Acquire => (true, false),
        AtomicOrdering::Release => (false, true),
        AtomicOrdering::AcqRel | AtomicOrdering::SeqCst => (true, true),
        _ => (false, false),
    }
}

/// llvm.fence
struct Fence;

impl<'a> Rule<'a> for Fence {
    type Root = llvm::FenceOp;

    fn rewrite(&self, r: &llvm::FenceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        const R: u8 = 2;
        const W: u8 = 1;
        if !single_thread(r.syncscope.as_ref()) {
            let (pred, succ) = match r.ordering {
                AtomicOrdering::Acquire => (R, R | W),
                AtomicOrdering::Release => (R | W, W),
                _ => (R | W, R | W),
            };
            rw.create(&riscv::Fence { pred, succ }, op);
        }
        rw.erase(op);
        true
    }
}

/// 原子操作的宽度：字（`lr.w` / `amo*.w`）、双字（RV64）、比字窄（`w` 位，在所在的字里掩码操作）
#[derive(Clone, Copy, PartialEq, Eq)]
enum Width {
    Word,
    Double,
    Narrow(u32),
}

impl Width {
    /// 值的位宽 `w` 在寄存器宽 `xlen` 下
    const fn of(w: u32, xlen: u32) -> Option<Self> {
        match w {
            8 | 16 => Some(Self::Narrow(w)),
            32 => Some(Self::Word),
            64 if xlen != RV32 => Some(Self::Double),
            _ => None,
        }
    }
}

/// 比字窄的值所在的字：（对齐的地址，位移，掩码）
fn locate<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, ptr: ValueId, w: u32) -> (ValueId, ValueId, ValueId) {
    let aligned = e.andi(ptr, -4);
    let byte = e.andi(ptr, 3);
    let shift = e.slli(byte, 3);
    let ones = e.li((1i64 << w) - 1);
    let mask = e.sll(ones, shift);
    (aligned, shift, mask)
}

/// `word` 的掩码内换成 `field`（已移到位）：`word ^ ((word ^ field) & mask)`
fn insert<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, word: ValueId, field: ValueId, mask: ValueId) -> ValueId {
    let d = e.xor(word, field);
    let d = e.and(d, mask);
    e.xor(word, d)
}

/// 掩码选择 `c`（0 / 1）`? a : b`
fn pick<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, c: ValueId, a: ValueId, b: ValueId) -> ValueId {
    let m = e.neg(c);
    insert(e, b, a, m)
}

/// LR/SC 循环，插在 `e` 的位置之前（所在块从那里拆开）：循环头 `lr` 取旧字；给了 `check` 时它给出的两个值不等就跳出
/// 循环（`cmpxchg`）；`merge` 由旧字算要写回的字，`sc` 失败回循环头。返回旧字（循环头里定义，支配之后的代码）
fn llsc<X: RvXlen>(
    e: &mut Emit<'_, '_, '_, X>,
    addr: ValueId,
    double: bool,
    (aq, rl): (bool, bool),
    check: Option<&dyn Fn(&mut Emit<'_, '_, '_, X>, ValueId) -> (ValueId, ValueId)>,
    merge: &dyn Fn(&mut Emit<'_, '_, '_, X>, ValueId) -> ValueId,
) -> Option<ValueId> {
    let z = e.zero();
    let at = e.at();
    let from = e.rw.ssa().op(at).parent_block()?;
    let head = e.rw.split_block(at);
    let body = if check.is_some() { e.rw.split_block(at) } else { head };
    let cont = e.rw.split_block(at);
    e.rw.create_at(&riscv::Fallthrough { dest: head, dest_args: Vec::new() }, At::End(from));
    // 各块先放一个占位的终结，指令插在它前面，最后换成条件跳转
    let hold = |e: &mut Emit<'_, '_, '_, X>, b| e.rw.create_at(&riscv::Fallthrough { dest: cont, dest_args: Vec::new() }, At::End(b));
    let rd = Gpr::default();
    let h = hold(e, head);
    let mut l = Emit::<X>::new(e.rw, h);
    // seq_cst 同 LLVM：lr.aqrl、sc.rl
    let old = if double { l.v(&riscv::LrD { rs1: addr, rd, aq, rl: aq && rl }) } else { l.v(&riscv::LrW { rs1: addr, rd, aq, rl: aq && rl }) };
    if let Some(check) = check {
        let (a, b) = check(&mut l, old);
        l.rw.create(&riscv::Bcond { rs1: a, rs2: b, cond: 1, dest: cont, dest_args: Vec::new(), fall: body, fall_args: Vec::new() }, h);
        l.rw.erase(h);
    }
    let s = if check.is_some() { hold(e, body) } else { h };
    let mut l = Emit::<X>::new(e.rw, s);
    let new = merge(&mut l, old);
    let fail = if double { l.v(&riscv::ScD { rs2: new, rs1: addr, rd, aq: false, rl }) } else { l.v(&riscv::ScW { rs2: new, rs1: addr, rd, aq: false, rl }) };
    l.rw.create(&riscv::Bcond { rs1: fail, rs2: z, cond: 1, dest: head, dest_args: Vec::new(), fall: cont, fall_args: Vec::new() }, s);
    l.rw.erase(s);
    Some(old)
}

/// 字段里的值（已右移到低位、比字窄时按 `signed` 扩展）与 `v` 比，`max` 为真时取大的：返回选中的
fn extreme<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, field: ValueId, v: ValueId, signed: bool, max: bool) -> ValueId {
    let (a, b) = if max { (field, v) } else { (v, field) };
    let take_v = if signed { e.slt(a, b) } else { e.sltu(a, b) };
    pick(e, take_v, v, field)
}

/// llvm.atomicrmw
struct AtomicRmw<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for AtomicRmw<X> {
    type Root = llvm::AtomicRMWOp;

    fn rewrite(&self, r: &llvm::AtomicRMWOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let xlen = X::BITS;
        let Some(Class::X(w)) = Class::of_xlen(rw.ssa().value(r.val).ty(), xlen) else { return false };
        let Some(width) = Width::of(w, xlen) else { return false };
        let bin = r.bin_op;
        if !matches!(
            bin,
            AtomicBinOp::Xchg | AtomicBinOp::Add | AtomicBinOp::Sub | AtomicBinOp::And | AtomicBinOp::Nand | AtomicBinOp::Or | AtomicBinOp::Xor | AtomicBinOp::Max | AtomicBinOp::Min | AtomicBinOp::Umax | AtomicBinOp::Umin
        ) {
            return false;
        }
        let ord = bits(r.ordering);
        let mut e = Emit::<X>::new(rw, op);
        let (Some(ptr), Some(val)) = (e.get(r.ptr), e.get(r.val)) else { return false };
        let v = match width {
            Width::Narrow(w) => narrow(&mut e, bin, ord, ptr, val, w),
            Width::Word | Width::Double => word(&mut e, bin, ord, ptr, val, width == Width::Double),
        };
        let Some(v) = v else { return false };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 字 / 双字的 `atomicrmw`：有 AMO 的一条，`nand` 用 LR/SC 循环
fn word<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, bin: AtomicBinOp, (aq, rl): (bool, bool), rs1: ValueId, val: ValueId, double: bool) -> Option<ValueId> {
    let rd = Gpr::default();
    if bin == AtomicBinOp::Nand {
        return llsc(e, rs1, double, (aq, rl), None, &|l, old| {
            let x = l.and(old, val);
            l.xori(x, -1)
        });
    }
    let rs2 = if bin == AtomicBinOp::Sub { e.neg(val) } else { val };
    Some(match (bin, double) {
        (AtomicBinOp::Xchg, false) => e.v(&riscv::AmoswapW { rs2, rs1, rd, aq, rl }),
        (AtomicBinOp::Add | AtomicBinOp::Sub, false) => e.v(&riscv::AmoaddW { rs2, rs1, rd, aq, rl }),
        (AtomicBinOp::And, false) => e.v(&riscv::AmoandW { rs2, rs1, rd, aq, rl }),
        (AtomicBinOp::Or, false) => e.v(&riscv::AmoorW { rs2, rs1, rd, aq, rl }),
        (AtomicBinOp::Xor, false) => e.v(&riscv::AmoxorW { rs2, rs1, rd, aq, rl }),
        (AtomicBinOp::Max, false) => e.v(&riscv::AmomaxW { rs2, rs1, rd, aq, rl }),
        (AtomicBinOp::Min, false) => e.v(&riscv::AmominW { rs2, rs1, rd, aq, rl }),
        (AtomicBinOp::Umax, false) => e.v(&riscv::AmomaxuW { rs2, rs1, rd, aq, rl }),
        (AtomicBinOp::Umin, false) => e.v(&riscv::AmominuW { rs2, rs1, rd, aq, rl }),
        (AtomicBinOp::Xchg, true) => e.v(&riscv::AmoswapD { rs2, rs1, rd, aq, rl }),
        (AtomicBinOp::Add | AtomicBinOp::Sub, true) => e.v(&riscv::AmoaddD { rs2, rs1, rd, aq, rl }),
        (AtomicBinOp::And, true) => e.v(&riscv::AmoandD { rs2, rs1, rd, aq, rl }),
        (AtomicBinOp::Or, true) => e.v(&riscv::AmoorD { rs2, rs1, rd, aq, rl }),
        (AtomicBinOp::Xor, true) => e.v(&riscv::AmoxorD { rs2, rs1, rd, aq, rl }),
        (AtomicBinOp::Max, true) => e.v(&riscv::AmomaxD { rs2, rs1, rd, aq, rl }),
        (AtomicBinOp::Min, true) => e.v(&riscv::AmominD { rs2, rs1, rd, aq, rl }),
        (AtomicBinOp::Umax, true) => e.v(&riscv::AmomaxuD { rs2, rs1, rd, aq, rl }),
        (AtomicBinOp::Umin, true) => e.v(&riscv::AmominuD { rs2, rs1, rd, aq, rl }),
        _ => return None,
    })
}

/// 比字窄（`w` 位）的 `atomicrmw`：在 `ptr` 所在的对齐字里操作，返回旧值（按约定符号扩展）
fn narrow<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, bin: AtomicBinOp, (aq, rl): (bool, bool), ptr: ValueId, val: ValueId, w: u32) -> Option<ValueId> {
    let rd = Gpr::default();
    let (aligned, shift, mask) = locate(e, ptr, w);
    let x = e.zext(val, w);
    let inc = e.sll(x, shift);
    let old = match bin {
        AtomicBinOp::And => {
            let outside = e.xori(mask, -1);
            let rs2 = e.or(inc, outside);
            e.v(&riscv::AmoandW { rs2, rs1: aligned, rd, aq, rl })
        }
        AtomicBinOp::Or => e.v(&riscv::AmoorW { rs2: inc, rs1: aligned, rd, aq, rl }),
        AtomicBinOp::Xor => e.v(&riscv::AmoxorW { rs2: inc, rs1: aligned, rd, aq, rl }),
        AtomicBinOp::Max | AtomicBinOp::Min | AtomicBinOp::Umax | AtomicBinOp::Umin => {
            let signed = matches!(bin, AtomicBinOp::Max | AtomicBinOp::Min);
            let max = matches!(bin, AtomicBinOp::Max | AtomicBinOp::Umax);
            // 比较用的值：有符号的按约定已符号扩展，无符号的零扩展
            let v = if signed { val } else { x };
            llsc(e, aligned, false, (aq, rl), None, &|l, old| {
                let f = l.srl(old, shift);
                let f = if signed { l.sext(f, w) } else { l.zext(f, w) };
                let pick = extreme(l, f, v, signed, max);
                let pick = l.zext(pick, w);
                let field = l.sll(pick, shift);
                insert(l, old, field, mask)
            })?
        }
        _ => llsc(e, aligned, false, (aq, rl), None, &|l, old| {
            let new = match bin {
                AtomicBinOp::Xchg => inc,
                AtomicBinOp::Add => l.add(old, inc),
                AtomicBinOp::Sub => l.sub(old, inc),
                // nand：掩码外的位由 insert 保留
                _ => {
                    let t = l.and(old, inc);
                    l.xori(t, -1)
                }
            };
            insert(l, old, new, mask)
        })?,
    };
    let v = e.srl(old, shift);
    Some(e.sext(v, w))
}

/// llvm.cmpxchg：结果 {旧值, 是否相等}
struct CmpXchg<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for CmpXchg<X> {
    type Root = llvm::AtomicCmpXchgOp;

    fn rewrite(&self, r: &llvm::AtomicCmpXchgOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let xlen = X::BITS;
        let Some(Class::X(w)) = Class::of_xlen(rw.ssa().value(r.val).ty(), xlen) else { return false };
        let Some(width) = Width::of(w, xlen) else { return false };
        let Some(leaves) = agg::leaves_of(&r.res, xlen) else { return false };
        let (s_aq, s_rl) = bits(r.success_ordering);
        let (f_aq, _) = bits(r.failure_ordering);
        let ord = (s_aq || f_aq, s_rl);
        let mut e = Emit::<X>::new(rw, op);
        let (Some(ptr), Some(cmp), Some(new)) = (e.get(r.ptr), e.get(r.cmp), e.get(r.val)) else { return false };
        let (old, ok) = match width {
            Width::Word | Width::Double => {
                let double = width == Width::Double;
                let Some(old) = llsc(&mut e, ptr, double, ord, Some(&|_, old| (old, cmp)), &|_, _| new) else { return false };
                let d = e.xor(old, cmp);
                (old, e.seqz(d))
            }
            Width::Narrow(w) => {
                let (aligned, shift, mask) = locate(&mut e, ptr, w);
                let c = e.zext(cmp, w);
                let want = e.sll(c, shift);
                let n = e.zext(new, w);
                let put = e.sll(n, shift);
                let Some(word) = llsc(
                    &mut e,
                    aligned,
                    false,
                    ord,
                    Some(&|l, old| (l.and(old, mask), want)),
                    &|l, old| insert(l, old, put, mask),
                ) else {
                    return false;
                };
                let got = e.and(word, mask);
                let d = e.xor(got, want);
                let ok = e.seqz(d);
                let v = e.srl(word, shift);
                (e.sext(v, w), ok)
            }
        };
        let ty = r.res.clone().into_static();
        let Some(v) = agg::assemble(e.rw, op, &ty, &leaves, &[alloc::vec![old], alloc::vec![ok]]) else { return false };
        rw.replace(op, &[v]);
        true
    }
}

/// 登记本文件的规则
pub(super) fn register<X: RvXlen>(t: &mut RuleTable) {
    t.add(Fence).add(AtomicRmw::<X> { _x: core::marker::PhantomData }).add(CmpXchg::<X> { _x: core::marker::PhantomData });
}
