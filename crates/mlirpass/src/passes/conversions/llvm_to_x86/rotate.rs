//! `llvm.intr.fshl` / `fshr`（漏斗移位；两个操作数相同即循环移位）。
//!
//! - 64 位、两个操作数相同：常量位移选 `rol` / `ror` 立即数，可变位移把位移量拷进 `rcx` 选 `rol` / `ror cl`
//!   （硬件按 64 取模，正合漏斗移位的语义）；
//! - 其余：位移量按位宽取模后用两次移位或起来（另一半先多移一位，避开移满位宽），窄整数补回符号扩展的约定。

use mlircontext::{OpId, ValueId};
use mlirformat::dialects::{llvm, x86};

use super::super::isel::Isel as _;
use super::super::Cast;
use super::emit::{Emit, XV, phys};
use crate::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(Fshl).add(Fshr);
}

fn width(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<u32> {
    rw.ssa().value(v).ty().int_width().map(|(w, _)| w).filter(|w| matches!(w, 8 | 16 | 32 | 64))
}

/// `fshl(a, b, c)`：`left` 为假时是 `fshr`
fn funnel(rw: &mut Rewriter<'_, '_>, op: OpId, a: ValueId, b: ValueId, c: ValueId, left: bool) -> bool {
    let Some(w) = width(rw, a) else { return false };
    let mut e = Emit::new(rw, op);
    let (Some(x), Some(y), Some(n)) = (e.get(a), e.get(b), e.get(c)) else { return false };
    let r = match (e.const_int(c), a == b && w == 64) {
        (Some(k), _) if k.rem_euclid(i64::from(w)) == 0 => {
            if left { x } else { y }
        }
        (Some(k), true) => {
            let imm = k.rem_euclid(64);
            if left {
                e.v(&x86::RolRi { src1: x, imm, dst: XV, ..Default::default() })
            } else {
                e.v(&x86::RorRi { src1: x, imm, dst: XV, ..Default::default() })
            }
        }
        (None, true) => {
            let cl = e.mv_to(n, phys(1));
            if left {
                e.v(&x86::RolRf { src1: x, cl, dst: XV, ..Default::default() })
            } else {
                e.v(&x86::RorRf { src1: x, cl, dst: XV, ..Default::default() })
            }
        }
        (Some(k), false) => {
            let k = k.rem_euclid(i64::from(w)) as u32;
            let (ua, ub) = (x, if w < 64 { e.zext(y, w) } else { y });
            // fshl = (a << k) | (b >> (w - k))；fshr = (a << (w - k)) | (b >> k)
            let (l, rr) = if left { (k, w - k) } else { (w - k, k) };
            let p = e.shl(ua, l as u8);
            let q = e.lshr(ub, rr as u8);
            let r = e.or(p, q);
            if w < 64 { e.sext(r, w) } else { r }
        }
        (None, false) => {
            // m = c mod w；fshl = (a << m) | ((b >> 1) >> (w - 1 - m))，fshr = ((a << 1) << (w - 1 - m)) | (b >> m)
            let m = e.and_imm(n, u64::from(w - 1));
            let mask = e.li(i64::from(w - 1));
            let rest = e.sub(mask, m);
            let (ua, ub) = (x, if w < 64 { e.zext(y, w) } else { y });
            let (p, q) = if left {
                let p = e.shift_var(0, ua, m);
                let b1 = e.lshr(ub, 1);
                (p, e.shift_var(1, b1, rest))
            } else {
                let a1 = e.shl(ua, 1);
                (e.shift_var(0, a1, rest), e.shift_var(1, ub, m))
            };
            let r = e.or(p, q);
            if w < 64 { e.sext(r, w) } else { r }
        }
    };
    Cast::replace(e.rw, op, &[r]);
    true
}

struct Fshl;

impl<'a> Rule<'a> for Fshl {
    type Root = llvm::FshlOp;

    fn rewrite(&self, r: &llvm::FshlOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        funnel(rw, op, r.a, r.b, r.c, true)
    }
}

struct Fshr;

impl<'a> Rule<'a> for Fshr {
    type Root = llvm::FshrOp;

    fn rewrite(&self, r: &llvm::FshrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        funnel(rw, op, r.a, r.b, r.c, false)
    }
}
