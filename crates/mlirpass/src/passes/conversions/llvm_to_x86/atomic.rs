//! 原子读改写的选指令规则：`cmpxchg`、`atomicrmw`、`fence`。不是 pass。原子取数 / 存数见 `mem.rs`（x86 的取数、存数本来就是原子的）。
//!
//! - `cmpxchg`：期望值放进 `rax`（按值的位宽），`lock cmpxchg [p], 新值`；旧值在 `rax`，ZF 表示相等。结果 {旧值, 相等}
//!   只给 `extractvalue` 用：旧值按约定符号扩展，相等是紧跟着的 `sete`。
//! - `atomicrmw`：`xchg` → `xchg [p], r`（带内存操作数时自带锁），`add` → `lock xadd`，`sub` → `lock xadd` 加相反数；
//!   其余（`and` / `or` / `xor` / `nand`、最值、浮点）要 `cmpxchg` 循环，还没做（规则不匹配）。
//! - x86 是 TSO：各种序都用同一条带锁的指令（本身就是全屏障）。
//! - `fence`：`mfence`；单线程作用域（`atomic_signal_fence`）不出指令。

use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, ValueId};
use mlirformat::dialects::llvm::{self, AtomicBinOp};
use mlirformat::dialects::x86::{self, EncVariant, Gpr, Size};

use super::super::isel::Isel as _;
use super::super::Cast;
use super::emit::{CC_E, Class, Emit, XV, at};
use crate::{Rewriter, Rule, RuleTable};

/// 整数 / 指针值的位宽与访存大小
fn int_size(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<(u32, Size)> {
    let w = Class::of(rw.ssa().value(v).ty())?.width()?;
    let s = match w {
        8 => Size::B,
        16 => Size::W,
        32 => Size::D,
        64 => Size::Q,
        _ => return None,
    };
    Some((w, s))
}

/// 按位宽 `s` 的虚拟寄存器
const fn sized(s: Size) -> Gpr {
    Gpr { size: s, num: None }
}

/// 按位宽 `s` 的 `rax`
const fn rax(s: Size) -> Gpr {
    Gpr { size: s, num: Some(0) }
}

/// 位宽 `w` 的读出值回到约定（符号扩展到 64 位）
fn widen(e: &mut Emit<'_, '_, '_>, v: ValueId, w: u32) -> ValueId {
    if w < 64 { e.sext(v, w) } else { e.mv_to(v, XV) }
}

/// llvm.cmpxchg
struct CmpXchg;

impl<'a> Rule<'a> for CmpXchg {
    type Root = llvm::AtomicCmpXchgOp;

    fn rewrite(&self, r: &llvm::AtomicCmpXchgOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((w, s)) = int_size(rw, r.cmp) else { return false };
        let res = rw.ssa().op(op).result(0);
        let users: Vec<OpId> = rw.ssa().value(res).uses().iter().map(|u| u.op).collect();
        if !users.iter().all(|&u| rw.ssa().op(u).is::<llvm::ExtractValueOp>()) {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let (Some(want), Some(new), Some(p)) = (e.get(r.cmp), e.get(r.val), e.get(r.ptr)) else { return false };
        let a = e.mv_to(want, rax(s));
        // `lock` 前缀的那一行（第 2 行）
        let lock = EncVariant(2);
        let (base, index, addr) = (Some(p), None, at(0));
        let x = match s {
            Size::B => e.op(&x86::CmpxchgMr8 { src1: new, al: a, base, index, addr, enc: lock, al_out: rax(s), ..Default::default() }),
            Size::W => e.op(&x86::CmpxchgMr16 { src1: new, ax: a, base, index, addr, enc: lock, ax_out: rax(s), ..Default::default() }),
            Size::D => e.op(&x86::CmpxchgMr32 { src1: new, eax: a, base, index, addr, enc: lock, eax_out: rax(s), ..Default::default() }),
            Size::Q => e.op(&x86::CmpxchgMr64 { src1: new, rax: a, base, index, addr, enc: lock, rax_out: rax(s), ..Default::default() }),
        };
        let (old, zf) = (e.rw.ssa().op(x).result(0), e.rw.ssa().op(x).result(1));
        // `sete` 紧跟着 `cmpxchg`（中间只有不改标志的 `mov`）
        let eq = e.setcc(zf, CC_E);
        let old = widen(&mut e, old, w);
        for u in users {
            let Some(x) = e.rw.ssa().op(u).get::<llvm::ExtractValueOp>() else { continue };
            let v = match x.position.dense_values().and_then(|p| p.first().copied()) {
                Some(0) => old,
                Some(1) => eq,
                _ => continue,
            };
            Cast::replace(e.rw, u, &[v]);
        }
        e.rw.erase(op);
        true
    }
}

/// llvm.atomicrmw
struct AtomicRmw;

impl<'a> Rule<'a> for AtomicRmw {
    type Root = llvm::AtomicRMWOp;

    fn rewrite(&self, r: &llvm::AtomicRMWOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((w, s)) = int_size(rw, r.val) else { return false };
        if !matches!(r.bin_op, AtomicBinOp::Xchg | AtomicBinOp::Add | AtomicBinOp::Sub) {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let (Some(x), Some(p)) = (e.get(r.val), e.get(r.ptr)) else { return false };
        let (base, index, addr) = (Some(p), None, at(0));
        let old = match r.bin_op {
            AtomicBinOp::Xchg => e.v(&x86::XchgMr { src1: x, base, index, addr, dst: sized(s), ..Default::default() }),
            _ => {
                let x = if r.bin_op == AtomicBinOp::Sub { e.neg(x) } else { x };
                // `lock xadd` 那一行：各位宽依次 m16、m32、m64、m8，各自不带锁、带锁两行
                let row: u8 = match s {
                    Size::W => 1,
                    Size::D => 3,
                    Size::Q => 5,
                    Size::B => 7,
                };
                e.v(&x86::XaddMr { src1: x, base, index, addr, enc: EncVariant(row + 1), dst: sized(s), ..Default::default() })
            }
        };
        let old = widen(&mut e, old, w);
        Cast::replace(e.rw, op, &[old]);
        true
    }
}

/// llvm.fence
struct Fence;

impl<'a> Rule<'a> for Fence {
    type Root = llvm::FenceOp;

    fn rewrite(&self, r: &llvm::FenceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let single = matches!(&r.syncscope, Some(Attribute::Str { lit, .. }) if &**lit == "singlethread");
        let mut e = Emit::new(rw, op);
        if !single {
            e.op(&x86::Mfence::default());
        }
        e.rw.erase(op);
        true
    }
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(CmpXchg).add(AtomicRmw).add(Fence);
}
