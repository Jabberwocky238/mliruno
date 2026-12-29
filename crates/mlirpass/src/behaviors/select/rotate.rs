//! `llvm.intr.fshl` / `fshr`（漏斗移位；两个操作数相同即循环移位）的 [`Select`]。
//!
//! 目标有专门指令的情形先交给 [`ISel::funnel`]（x86 64 位同操作数的 `rol` / `ror`，aarch64 的 `extr` / `rorv`）；
//! 其余位移量按位宽取模后用两次移位或起来（可变位移时另一半先多移一位，避开移满位宽），窄整数补回符号扩展的约定
//! （高位不定义的约定下不补，见 [`HighBits::ANYEXT`]）。

use mlirformat::Shaped;
use mlircontext::{OpId, ValueId, Context};
use mlirformat::dialects::llvm;

use super::{HighBits, Funnel, ISel, ISelTarget, Select, SelectRule};
use crate::RuleTable;

/// `fshl(a, b, c)`：`left` 为假时是 `fshr`
fn funnel<'s, 'a: 's, E: ISel<'s, 'a>>(ctx: &Context, e: &mut E, op: OpId, a: ValueId, b: ValueId, c: ValueId, left: bool) -> bool {
    let Some(w) = Shaped::int_width_of(e.rw().ssa().value(a).ty(), ctx).map(|(w, _)| w).filter(|w| matches!(w, 8 | 16 | 32 | 64)) else { return false };
    let loose = E::HighBits::ANYEXT && w <= 32;
    let (Some(x), Some(y), Some(n)) = (e.get(a), e.get(b), e.get(c)) else { return false };
    let k = e.const_int(ctx, c).map(|k| u32::try_from(k.rem_euclid(i64::from(w))).unwrap_or(0));
    let ext = |e: &mut E, r: ValueId| if w < E::XLEN && !loose { e.sext(r, w) } else { r };
    let fast = if k == Some(0) { Some(if left { x } else { y }) } else { e.funnel(&Funnel { w, left, same: a == b, loose, x, y, k, n }) };
    let r = match (fast, k) {
        (Some(r), _) => r,
        (None, Some(k)) => {
            let ub = if w < E::XLEN { e.zext(y, w) } else { y };
            // fshl = (a << k) | (b >> (w - k))；fshr = (a << (w - k)) | (b >> k)
            let (l, rr) = if left { (k, w - k) } else { (w - k, k) };
            let p = e.shl(x, l as u8);
            let q = e.lshr(ub, rr as u8);
            let r = e.or(p, q);
            ext(e, r)
        }
        (None, None) => {
            // m = c mod w；fshl = (a << m) | ((b >> 1) >> (w - 1 - m))，fshr = ((a << 1) << (w - 1 - m)) | (b >> m)
            let m = e.and_imm(n, u64::from(w - 1));
            let mask = e.li(i64::from(w - 1));
            let rest = e.sub(mask, m);
            let ub = if w < E::XLEN { e.zext(y, w) } else { y };
            let (p, q) = if left {
                let p = e.shl_var(x, m);
                let b1 = e.lshr(ub, 1);
                (p, e.lshr_var(b1, rest))
            } else {
                let a1 = e.shl(x, 1);
                (e.shl_var(a1, rest), e.lshr_var(ub, m))
            };
            let r = e.or(p, q);
            ext(e, r)
        }
    };
    e.replace(op, &[r]);
    true
}

impl<'a> Select<'a> for llvm::FshlOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let ctx = &e.ir().ctx().clone();
        let r = self;
        funnel(ctx, e, op, r.a, r.b, r.c, true)
    }
}

impl<'a> Select<'a> for llvm::FshrOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let ctx = &e.ir().ctx().clone();
        let r = self;
        funnel(ctx, e, op, r.a, r.b, r.c, false)
    }
}

/// 登记本文件的规则（目标 `T`）
pub(crate) fn register<T: ISelTarget>(t: &mut RuleTable, target: T) {
    t.add(SelectRule::<T, llvm::FshlOp>::new(target)).add(SelectRule::<T, llvm::FshrOp>::new(target));
}
