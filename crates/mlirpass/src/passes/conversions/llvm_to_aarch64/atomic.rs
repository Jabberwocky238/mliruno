//! 原子读改写的选指令规则：`cmpxchg`、`atomicrmw`、`fence`。不是 pass。原子取数 / 存数见 `mem.rs`。
//!
//! - `cmpxchg` / `atomicrmw` 调 libgcc / compiler-rt 的 outline atomics（`__aarch64_{cas,swp,ldadd,ldclr,ldeor,ldset}<N>_<序>`，
//!   同 clang 在 Linux 上默认的 `-moutline-atomics`）：运行时有 LSE 用单条指令，没有用 LDXR/STXR 循环。
//!   序：monotonic → `relax`，acquire → `acq`，release → `rel`，acq_rel / seq_cst → `acq_rel`。
//! - `atomicrmw`：`xchg` → `swp`，`add` → `ldadd`，`sub` → `ldadd` 加相反数，`_and` → `ldclr` 清掉取反的位，`_or` → `ldset`，
//!   `_xor` → `ldeor`；其余（`nand`、最值、浮点）不转。
//! - `cmpxchg` 的结果 {旧值, 相等} 只给 `extractvalue` 用：旧值是调用结果，相等是旧值与期望值比较（高位不定义的约定下
//!   32 位用 W 比较、更窄的先零扩展）。
//! - `fence`：`dmb ish`；单线程作用域（`atomic_signal_fence`）不出指令。

use alloc::format;

use mlircontext::{OpId, ValueId};
use mlirformat::dialects::llvm::{self, AtomicBinOp, AtomicOrdering};

use crate::behaviors::{cmpxchg_users, deliver_cmpxchg, ISel as _};
use crate::passes::conversions::Cast;
use mlirformat::dialects::aarch64::Aapcs64;
use super::ctrl::{Conv, emit_call, emit_call_regs};
use super::emit::{Class, Emit};
use crate::RuleRewriter;

/// 条件码：相等
const EQ: u8 = 0;

/// outline atomics 的序后缀
fn suffix(o: AtomicOrdering) -> &'static str {
    match o {
        AtomicOrdering::NotAtomic | AtomicOrdering::Unordered | AtomicOrdering::Monotonic => "relax",
        AtomicOrdering::Acquire => "acq",
        AtomicOrdering::Release => "rel",
        AtomicOrdering::AcqRel | AtomicOrdering::SeqCst => "acq_rel",
    }
}

/// 整数 / 指针值的类与字节数（1、2、4、8）
fn int_bytes(rw: &RuleRewriter<'_, '_>, v: ValueId) -> Option<(Class, u32)> {
    let ctx = rw.ctx();
    let c = Class::of(ctx, rw.ssa().value(v).ty())?;
    let n = match c.width()? {
        8 => 1,
        16 => 2,
        32 => 4,
        64 => 8,
        _ => return None,
    };
    Some((c, n))
}

/// llvm.cmpxchg（[`ISel::cmpxchg`](crate::behaviors::ISel::cmpxchg) 的目标原语）
pub(super) fn cmpxchg(rw: &mut RuleRewriter<'_, '_>, op: OpId, r: &llvm::AtomicCmpXchgOp) -> bool {
    let ctx = rw.ctx();
    let Some((c, n)) = int_bytes(rw, r.cmp) else { return false };
    // 失败序是 acquire 而成功序只有 release 时取两者之和
    let o = match (r.success_ordering, r.failure_ordering) {
        (AtomicOrdering::Release, AtomicOrdering::Acquire | AtomicOrdering::SeqCst) => AtomicOrdering::AcqRel,
        (s, _) => s,
    };
    let name = format!("__aarch64_cas{n}_{}", suffix(o));
    let mut e = Emit::new(rw, op);
    let Some(users) = cmpxchg_users(&e, op) else { return false };
    let Some(old) = emit_call(ctx, &mut e, Ok(name), &[r.cmp, r.val, r.ptr], &Conv::<Aapcs64>::default(), &[c]).and_then(|v| v.first().copied()) else {
        return false;
    };
    let Some(want) = e.get(r.cmp) else { return false };
    // 高位不定义的约定：32 位用 W 比较，更窄的两边先零扩展
    let w = n * 8;
    let f = match w {
        8 | 16 => {
            let (a, b) = (e.zext(old, w), e.zext(want, w));
            e.cmp(a, b)
        }
        32 => e.w32().cmp(old, want),
        _ => e.cmp(old, want),
    };
    let eq = e.setcc(f, EQ);
    deliver_cmpxchg(ctx, &mut e, users, old, eq);
    e.rw.erase(op);
    true
}

/// llvm.atomicrmw（[`ISel::atomic_rmw`](crate::behaviors::ISel::atomic_rmw) 的目标原语）
pub(super) fn atomic_rmw(rw: &mut RuleRewriter<'_, '_>, op: OpId, r: &llvm::AtomicRMWOp) -> bool {
    let ctx = rw.ctx();
    let Some((c, n)) = int_bytes(rw, r.val) else { return false };
    let base = match r.bin_op {
        AtomicBinOp::Xchg => "swp",
        AtomicBinOp::Add | AtomicBinOp::Sub => "ldadd",
        AtomicBinOp::And => "ldclr",
        AtomicBinOp::Or => "ldset",
        AtomicBinOp::Xor => "ldeor",
        _ => return false,
    };
    let name = format!("__aarch64_{base}{n}_{}", suffix(r.ordering));
    let mut e = Emit::new(rw, op);
    let Some(x) = e.get(r.val) else { return false };
    let arg = match r.bin_op {
        AtomicBinOp::Sub => e.neg(x),
        AtomicBinOp::And => {
            let ones = e.li(-1);
            e.xor(x, ones)
        }
        _ => x,
    };
    let Some(p) = e.get(r.ptr) else { return false };
    let Some(old) = emit_call_regs(ctx, &mut e, Ok(name), &[alloc::vec![arg], alloc::vec![p]], &[alloc::vec![c], alloc::vec![Class::X(64)]], &Conv::<Aapcs64>::default(), &[c]).and_then(|v| v.first().copied()) else {
        return false;
    };
    Cast::replace(e.rw, op, &[old]);
    true
}

