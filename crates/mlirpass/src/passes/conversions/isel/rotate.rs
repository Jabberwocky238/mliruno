//! `llvm.intr.fshl` / `fshr`（漏斗移位；两个操作数相同即循环移位）的选指令规则。不是 pass。
//!
//! 目标有专门指令的情形先交给 [`Isel::funnel`]（x86 64 位同操作数的 `rol` / `ror`，aarch64 的 `extr` / `rorv`）；
//! 其余位移量按位宽取模后用两次移位或起来（可变位移时另一半先多移一位，避开移满位宽），窄整数补回符号扩展的约定
//! （目标开了 [`IselTarget::LOOSE`] 且结果只被只看低位的使用者用到时不补）。

use mlircontext::{OpId, ValueId};
use mlirformat::dialects::llvm;

use super::super::Cast;
use super::{Isel, IselTarget, R, low_bits_only};
use crate::{Rewriter, Rule, RuleTable};

/// 交给 [`Isel::funnel`] 的一次漏斗移位
pub(in super::super) struct Funnel {
    /// 位宽（8 / 16 / 32 / 64）
    pub w: u32,
    /// `fshl`（否则 `fshr`）
    pub left: bool,
    /// 两个操作数相同（循环移位）
    pub same: bool,
    /// 窄结果不必补符号扩展
    pub loose: bool,
    pub x: ValueId,
    pub y: ValueId,
    /// 取模后的常量位移（不为 0）；可变位移为 `None`，位移量在 `n`
    pub k: Option<u32>,
    pub n: ValueId,
}

/// `fshl(a, b, c)`：`left` 为假时是 `fshr`
fn funnel<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, a: ValueId, b: ValueId, c: ValueId, left: bool) -> bool {
    let Some(w) = rw.ssa().value(a).ty().int_width().map(|(w, _)| w).filter(|w| matches!(w, 8 | 16 | 32 | 64)) else { return false };
    let loose = T::LOOSE && w < 64 && low_bits_only(rw, op);
    let mut e = T::emit(rw, op);
    let (Some(x), Some(y), Some(n)) = (e.get(a), e.get(b), e.get(c)) else { return false };
    let k = e.const_int(c).map(|k| u32::try_from(k.rem_euclid(i64::from(w))).unwrap_or(0));
    let ext = |e: &mut T::E<'_, '_, '_>, r: ValueId| if w < 64 && !loose { e.sext(r, w) } else { r };
    let fast = if k == Some(0) { Some(if left { x } else { y }) } else { e.funnel(&Funnel { w, left, same: a == b, loose, x, y, k, n }) };
    let r = match (fast, k) {
        (Some(r), _) => r,
        (None, Some(k)) => {
            let ub = if w < 64 { e.zext(y, w) } else { y };
            // fshl = (a << k) | (b >> (w - k))；fshr = (a << (w - k)) | (b >> k)
            let (l, rr) = if left { (k, w - k) } else { (w - k, k) };
            let p = e.shl(x, l as u8);
            let q = e.lshr(ub, rr as u8);
            let r = e.or(p, q);
            ext(&mut e, r)
        }
        (None, None) => {
            // m = c mod w；fshl = (a << m) | ((b >> 1) >> (w - 1 - m))，fshr = ((a << 1) << (w - 1 - m)) | (b >> m)
            let m = e.and_imm(n, u64::from(w - 1));
            let mask = e.li(i64::from(w - 1));
            let rest = e.sub(mask, m);
            let ub = if w < 64 { e.zext(y, w) } else { y };
            let (p, q) = if left {
                let p = e.shl_var(x, m);
                let b1 = e.lshr(ub, 1);
                (p, e.lshr_var(b1, rest))
            } else {
                let a1 = e.shl(x, 1);
                (e.shl_var(a1, rest), e.lshr_var(ub, m))
            };
            let r = e.or(p, q);
            ext(&mut e, r)
        }
    };
    Cast::replace(e.rw(), op, &[r]);
    true
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::FshlOp> {
    type Root = llvm::FshlOp;

    fn rewrite(&self, r: &llvm::FshlOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        funnel::<T>(rw, op, r.a, r.b, r.c, true)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::FshrOp> {
    type Root = llvm::FshrOp;

    fn rewrite(&self, r: &llvm::FshrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        funnel::<T>(rw, op, r.a, r.b, r.c, false)
    }
}

/// 登记本文件的规则（目标 `T`）
pub(in super::super) fn register<T: IselTarget>(t: &mut RuleTable) {
    t.add(R::<T, llvm::FshlOp>::new()).add(R::<T, llvm::FshrOp>::new());
}
