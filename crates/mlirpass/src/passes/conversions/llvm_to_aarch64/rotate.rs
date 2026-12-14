//! `llvm.intr.fshl` / `fshr`（漏斗移位；两个操作数相同即循环移位）。
//!
//! - 64 位：常量位移用 `extr`（相同操作数即 `ror #k`），可变位移的循环移位用 `rorv`（左移先取负）；
//! - 32 位（值按约定符号扩展在 x 里）：把一份移到高 32 位拼成 `L:L`（或 `a:b`），再 64 位 `extr` 取出，补符号扩展；
//! - 其余（可变位移、两个操作数不同）：按位宽取模后用 `lslv` / `lsrv` 拼（位移为 0 时另一半移两次避开移满位宽）。

use mlircontext::{OpId, ValueId};
use mlirformat::dialects::{aarch64, llvm};

use super::super::isel::Isel as _;
use super::super::Cast;
use super::emit::{Emit, XV};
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
    // 结果只被只看低位的使用者用到时不补符号扩展（见 `int.rs` 的 `low_bits_only`）
    let loose = w < 64 && super::super::isel::low_bits_only(rw, op);
    let mut e = Emit::new(rw, op);
    let (Some(x), Some(y), Some(n)) = (e.get(a), e.get(b), e.get(c)) else { return false };
    let same = a == b;
    let r = match e.const_int(c) {
        Some(k) => {
            let k = (k.rem_euclid(i64::from(w))) as u32;
            if k == 0 {
                if left { x } else { y }
            } else {
                // 都化成右移 s 位：fshr(a, b, s) = (a:b) >> s 的低 w 位
                let s = if left { w - k } else { k };
                if w == 64 {
                    e.v(&aarch64::Extr { rn: x, rm: y, rd: XV, lsb: s as u8 })
                } else {
                    // 低半放 b 的低 w 位于高位：(a : b << (64 - w)) >> (64 - w + s)
                    let lo = e.shl(y, (64 - w) as u8);
                    let r = e.v(&aarch64::Extr { rn: x, rm: lo, rd: XV, lsb: (64 - w + s) as u8 });
                    if loose { r } else { e.sext(r, w) }
                }
            }
        }
        None if same && w == 64 => {
            let amt = if left { e.neg(n) } else { n };
            e.v(&aarch64::Rorv { rn: x, rm: amt, rd: XV, ..Default::default() })
        }
        None => {
            // 通用：m = c mod w；fshl = (a << m) | ((b >> 1) >> (w - 1 - m))，fshr = ((a << 1) << (w - 1 - m)) | (b >> m)
            let mask = e.li(i64::from(w - 1));
            let m = e.and(n, mask);
            let rest = e.sub(mask, m);
            let (ua, ub) = if w < 64 { (x, e.zext(y, w)) } else { (x, y) };
            let (p, q) = if left {
                let p = e.v(&aarch64::Lslv { rn: ua, rm: m, rd: XV, ..Default::default() });
                let b1 = e.lshr(ub, 1);
                let q = e.v(&aarch64::Lsrv { rn: b1, rm: rest, rd: XV, ..Default::default() });
                (p, q)
            } else {
                let a1 = e.shl(ua, 1);
                let p = e.v(&aarch64::Lslv { rn: a1, rm: rest, rd: XV, ..Default::default() });
                let q = e.v(&aarch64::Lsrv { rn: ub, rm: m, rd: XV, ..Default::default() });
                (p, q)
            };
            let r = e.or(p, q);
            if w < 64 && !loose { e.sext(r, w) } else { r }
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
