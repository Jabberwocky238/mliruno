//! 原子操作的选指令规则（要 A 扩展）。不是 pass。映射同 LLVM 的 RISC-V 后端（psABI 表 A.6）：
//!
//! - `fence`：acquire `fence r,rw`、release `fence rw,w`、acq_rel / seq_cst `fence rw,rw`（没有 `fence.tso` 这条 op，
//!   acq_rel 用更强的那条）；单线程作用域（`atomic_signal_fence`）不出指令。
//! - `atomicrmw`（XLEN 宽的整数与指针；RV64 另有 `i32`）：`amo<op>.{w,d}`，排序换成 aq / rl 位（acquire aq、release rl、
//!   acq_rel / seq_cst 两个都置）；`sub` 是加负数。
//! - 比字窄的（`i8` / `i16`）同 LLVM 的掩码做法，对所在的对齐字操作：`and` / `or` / `xor` 是一条 `amo*.w`（`and` 的掩码外
//!   补 1）；`xchg` / `add` / `sub` 是 LR/SC 循环（`lr.w` 后只改掩码内的位，`sc.w` 失败重来）。结果右移回来再符号扩展。
//!   窄的 `max` / `min`、`nand`、浮点的不做。
//! - 原子读写见 `mem.rs`（普通读写前后加屏障）。

use mlircontext::{Attribute, OpId};
use mlirformat::At;
use mlirformat::dialects::llvm::{self, AtomicBinOp, AtomicOrdering};

use alloc::vec::Vec;
use mlirformat::dialects::riscv;
use mlircontext::ValueId;

use super::super::Cast;
use super::emit::{Class, Emit, RV32};
use crate::{Rewriter, Rule, RuleTable};

/// 单线程作用域
fn single_thread(scope: Option<&Attribute<'_>>) -> bool {
    matches!(scope, Some(Attribute::Str { lit, .. }) if &**lit == "singlethread")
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

/// llvm.atomicrmw
struct AtomicRmw {
    xlen: u32,
}

impl<'a> Rule<'a> for AtomicRmw {
    type Root = llvm::AtomicRMWOp;

    fn rewrite(&self, r: &llvm::AtomicRMWOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let xlen = self.xlen;
        let Some(Class::X(w)) = Class::of_xlen(rw.ssa().value(r.val).ty(), xlen) else { return false };
        // 双字的只有 RV64 有；比字窄的在所在的字里掩码操作
        let double = match w {
            8 | 16 | 32 => false,
            64 if xlen != RV32 => true,
            _ => return false,
        };
        let (aq, rl) = match r.ordering {
            AtomicOrdering::Acquire => (true, false),
            AtomicOrdering::Release => (false, true),
            AtomicOrdering::AcqRel | AtomicOrdering::SeqCst => (true, true),
            _ => (false, false),
        };
        let mut e = Emit::with_xlen(rw, op, xlen);
        let (Some(rs1), Some(val)) = (e.get(r.ptr), e.get(r.val)) else { return false };
        if w < 32 {
            let Some(v) = masked(&mut e, r.bin_op, aq, rl, rs1, val, w) else { return false };
            Cast::replace(e.rw, op, &[v]);
            return true;
        }
        let rs2 = if r.bin_op == AtomicBinOp::Sub { e.neg(val) } else { val };
        let rd = riscv::Gpr::default();
        let v = match (r.bin_op, double) {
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
            _ => return false,
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 比字窄（`w` 位）的 `atomicrmw`：在 `ptr` 所在的对齐字里操作，返回旧值（按约定符号扩展）；不支持的运算为 `None`
fn masked(e: &mut Emit<'_, '_, '_>, bin: AtomicBinOp, aq: bool, rl: bool, ptr: ValueId, val: ValueId, w: u32) -> Option<ValueId> {
    if !matches!(bin, AtomicBinOp::Xchg | AtomicBinOp::Add | AtomicBinOp::Sub | AtomicBinOp::And | AtomicBinOp::Or | AtomicBinOp::Xor) {
        return None;
    }
    let rd = riscv::Gpr::default();
    let aligned = e.andi(ptr, -4);
    let byte = e.andi(ptr, 3);
    let shift = e.slli(byte, 3);
    let ones = e.li((1i64 << w) - 1);
    let mask = e.sll(ones, shift);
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
        _ => {
            // 本块 → 循环块（lr.w、算新字、sc.w，失败回到循环头）→ 后续块
            let z = e.zero();
            let at = e.at();
            let from = e.rw.ssa().op(at).parent_block()?;
            let head = e.rw.split_block(at);
            let cont = e.rw.split_block(at);
            e.rw.create_at(&riscv::Fallthrough { dest: head, dest_args: Vec::new() }, At::End(from));
            // 先放一个占位的终结，循环体插在它前面，最后换成条件跳转
            let hold = e.rw.create_at(&riscv::Fallthrough { dest: cont, dest_args: Vec::new() }, At::End(head));
            let xlen = e.xlen();
            let mut l = Emit::with_xlen(e.rw, hold, xlen);
            // seq_cst 同 LLVM：lr.w.aqrl、sc.w.rl
            let old = l.v(&riscv::LrW { rs1: aligned, rd, aq, rl: aq && rl });
            let new = match bin {
                AtomicBinOp::Xchg => inc,
                AtomicBinOp::Add => l.add(old, inc),
                _ => l.sub(old, inc),
            };
            let d = l.xor(old, new);
            let d = l.and(d, mask);
            let merged = l.xor(old, d);
            let fail = l.v(&riscv::ScW { rs2: merged, rs1: aligned, rd, aq: false, rl });
            l.rw.create(&riscv::Bcond { rs1: fail, rs2: z, cond: 1, dest: head, dest_args: Vec::new(), fall: cont, fall_args: Vec::new() }, hold);
            l.rw.erase(hold);
            old
        }
    };
    let v = e.srl(old, shift);
    Some(e.sext(v, w))
}

/// 登记本文件的规则
pub(super) fn register(t: &mut RuleTable, xlen: u32) {
    t.add(Fence).add(AtomicRmw { xlen });
}
