//! 与目标无关的 llvm 内建函数选指令规则。不是 pass。值的约定：窄整数符号扩展到 64 位。
//!
//! - `memcpy` / `memmove`：常量长度不超过 64 字节且是 8 的倍数的展开成 64 位读写（先全读再全写）；其余与 `memset` 调 C 库的同名函数（同 llc）；`lifetime.*` 删掉（同 LLVM）。
//! - `ctlz`：零扩展后 64 位前导零个数，再减去高出来的 `64 - N` 位；`cttz`：窄的先在第 N 位放一个 1（0 时得 N），
//!   这时源不为 0（[`Isel::ctz_nonzero`]）。
//! - `ctpop`：SWAR（两位、四位、字节一组相加，再乘 `0x0101…` 取最高字节）。
//! - `bswap` / `bitreverse`：64 位翻转（[`Isel::reverse`]），窄的再算术右移 `64 - N` 位（结果正好符号扩展好）。
//! - `umax` / `umin` / `smax` / `smin`：比较 + 条件选择（符号扩展保持无符号大小关系，窄的也直接比）。
//! - `uadd.sat` / `usub.sat` / `sadd.sat` / `ssub.sat`：比 64 位窄的零 / 符号扩展后在 64 位里算准，再夹到范围内；
//!   64 位的：无符号按进位 / 借位选全 1 / 0，有符号按溢出选 `a` 的符号决定的极值。
//! - 读标志的选择紧跟产生它的比较（常量先物化好）。

use alloc::string::String;
use core::marker::PhantomData;

use mlircontext::{OpId, ValueId};
use mlirformat::dialects::llvm::{self, ICmpPredicate};

use super::super::Cast;
use super::{Isel, IselTarget, R};
use crate::consts::ConstQuery;
use crate::{Rewriter, Rule, RuleTable};

/// 整数位宽（2..=64）
fn width<T: IselTarget>(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<u32> {
    T::width_of(rw.ssa().value(v).ty()).filter(|&w| w > 1)
}

/// `a & c`（`c` 放不进逻辑立即数时先物化）
fn and_const<'s, 'a, E: Isel<'s, 'a>>(e: &mut E, a: ValueId, c: i64) -> ValueId {
    if E::imm_logic(c) {
        e.and_imm(a, c.cast_unsigned())
    } else {
        let k = e.li(c);
        e.and(a, k)
    }
}

/// 调 C 库函数 `name(args…)`（返回值丢掉），替换 `op`
fn libc<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, name: &str, args: &[ValueId]) -> bool {
    let mut e = T::emit(rw, op);
    if e.libcall(String::from(name), args, &[]).is_none() {
        return false;
    }
    e.rw().erase(op);
    true
}

/// 不超过这么多字节（至少 8）的常量长度复制就地展开成 64 位读写（同 llc 的 `MaxStoresPerMemcpy` 做法）；
/// 不是 8 的倍数时最后一个字从 `n - 8` 处读写，与前一个字重叠（同 LLVM 的 overlapping 展开）
const INLINE_COPY_BYTES: u64 = 64;

/// 常量长度 `len` 的小复制：全部先读再全部写（重叠的 memmove 也对），替换 `op`；不是小常量返回 `false`
fn copy_inline<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, dst: ValueId, src: ValueId, len: ValueId, volatile: &mlircontext::Attribute<'_>) -> bool {
    let Some(n) = rw.ssa().const_int(len).and_then(mlircontext::ApInt::as_u64) else { return false };
    if n < 8 || n > INLINE_COPY_BYTES || volatile.as_bool() != Some(false) {
        return false;
    }
    let mut e = T::emit(rw, op);
    // 地址取选指令后的值（直接用 llvm 的指针值会留下 unrealized_conversion_cast）
    let (Some(src), Some(dst)) = (e.get(src), e.get(dst)) else { return false };
    let mut offs: alloc::vec::Vec<i32> = (0..n / 8).map(|i| i32::try_from(i * 8).unwrap_or(0)).collect();
    if n % 8 != 0 {
        offs.push(i32::try_from(n - 8).unwrap_or(0));
    }
    let words: alloc::vec::Vec<ValueId> = offs.iter().map(|&o| e.load64(src, o)).collect();
    for (&o, w) in offs.iter().zip(words) {
        e.store64(dst, o, w);
    }
    e.rw().erase(op);
    true
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::MemcpyOp> {
    type Root = llvm::MemcpyOp;

    fn rewrite(&self, r: &llvm::MemcpyOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        copy_inline::<T>(rw, op, r.dst, r.src, r.len, &r.is_volatile) || libc::<T>(rw, op, "memcpy", &[r.dst, r.src, r.len])
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::MemmoveOp> {
    type Root = llvm::MemmoveOp;

    fn rewrite(&self, r: &llvm::MemmoveOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        copy_inline::<T>(rw, op, r.dst, r.src, r.len, &r.is_volatile) || libc::<T>(rw, op, "memmove", &[r.dst, r.src, r.len])
    }
}

/// `int` 实参只看低字节，符号扩展过的 `i8` 直接传
impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::MemsetOp> {
    type Root = llvm::MemsetOp;

    fn rewrite(&self, r: &llvm::MemsetOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        libc::<T>(rw, op, "memset", &[r.dst, r.val, r.len])
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::LifetimeStartOp> {
    type Root = llvm::LifetimeStartOp;

    fn rewrite(&self, _: &llvm::LifetimeStartOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        rw.erase(op);
        true
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::LifetimeEndOp> {
    type Root = llvm::LifetimeEndOp;

    fn rewrite(&self, _: &llvm::LifetimeEndOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        rw.erase(op);
        true
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::CountLeadingZerosOp> {
    type Root = llvm::CountLeadingZerosOp;

    fn rewrite(&self, r: &llvm::CountLeadingZerosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = width::<T>(rw, r.in_) else { return false };
        let mut e = T::emit(rw, op);
        let Some(x) = e.get(r.in_) else { return false };
        let z = e.zext(x, w);
        let n = e.clz(z);
        let n = if w < 64 { e.add_imm(n, -i64::from(64 - w)) } else { n };
        Cast::replace(e.rw(), op, &[n]);
        true
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::CountTrailingZerosOp> {
    type Root = llvm::CountTrailingZerosOp;

    fn rewrite(&self, r: &llvm::CountTrailingZerosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = width::<T>(rw, r.in_) else { return false };
        let mut e = T::emit(rw, op);
        let Some(x) = e.get(r.in_) else { return false };
        let n = if w < 64 {
            let bit = e.li(1i64 << w);
            let x = e.or(x, bit);
            e.ctz_nonzero(x)
        } else {
            e.ctz(x)
        };
        Cast::replace(e.rw(), op, &[n]);
        true
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::CtPopOp> {
    type Root = llvm::CtPopOp;

    fn rewrite(&self, r: &llvm::CtPopOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = width::<T>(rw, r.in_) else { return false };
        let mut e = T::emit(rw, op);
        let Some(x) = e.get(r.in_) else { return false };
        let v = e.zext(x, w);
        let a = e.lshr(v, 1);
        let a = and_const(&mut e, a, 0x5555_5555_5555_5555);
        let v = e.sub(v, a);
        let a = and_const(&mut e, v, 0x3333_3333_3333_3333);
        let b = e.lshr(v, 2);
        let b = and_const(&mut e, b, 0x3333_3333_3333_3333);
        let v = e.add(a, b);
        let b = e.lshr(v, 4);
        let v = e.add(v, b);
        let v = and_const(&mut e, v, 0x0f0f_0f0f_0f0f_0f0f);
        let h = e.li(0x0101_0101_0101_0101);
        let v = e.mul(v, h);
        let n = e.lshr(v, 56);
        Cast::replace(e.rw(), op, &[n]);
        true
    }
}

/// 相邻 `s` 位一组对换：`((x >> s) & m) | ((x & m) << s)`（给没有按位翻转指令的目标拼 `bitreverse`）
pub(in super::super) fn swap_bits<'s, 'a, E: Isel<'s, 'a>>(e: &mut E, x: ValueId, s: u8, m: i64) -> ValueId {
    let a = e.lshr(x, s);
    let a = and_const(e, a, m);
    let b = and_const(e, x, m);
    let b = e.shl(b, s);
    e.or(a, b)
}

/// bswap / bitreverse：64 位翻转后右移回来
fn reverse<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, x: ValueId, bytes: bool) -> bool {
    let Some(w) = width::<T>(rw, x) else { return false };
    let mut e = T::emit(rw, op);
    let Some(a) = e.get(x) else { return false };
    let Some(r) = e.reverse(a, bytes) else { return false };
    let r = if w < 64 { e.ashr(r, (64 - w) as u8) } else { r };
    Cast::replace(e.rw(), op, &[r]);
    true
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::ByteSwapOp> {
    type Root = llvm::ByteSwapOp;

    fn rewrite(&self, r: &llvm::ByteSwapOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reverse::<T>(rw, op, r.in_, true)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, llvm::BitReverseOp> {
    type Root = llvm::BitReverseOp;

    fn rewrite(&self, r: &llvm::BitReverseOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reverse::<T>(rw, op, r.in_, false)
    }
}

/// 比较 `a`、`b` 后按 `p` 成立选 `a`，否则 `b`
fn min_max<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, a: ValueId, b: ValueId, p: ICmpPredicate) -> bool {
    if width::<T>(rw, a).is_none() {
        return false;
    }
    let mut e = T::emit(rw, op);
    let (Some(x), Some(y)) = (e.get(a), e.get(b)) else { return false };
    let f = e.cmp(x, y);
    let r = e.select(f, <T::E<'_, '_, '_> as Isel<'_, '_>>::cc(p), x, y);
    Cast::replace(e.rw(), op, &[r]);
    true
}

/// 最值的四种
struct MinMax<O>(PhantomData<O>);

impl<'a, T: IselTarget> Rule<'a> for R<T, MinMax<llvm::UMaxOp>> {
    type Root = llvm::UMaxOp;

    fn rewrite(&self, r: &llvm::UMaxOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max::<T>(rw, op, r.a, r.b, ICmpPredicate::Ugt)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, MinMax<llvm::UMinOp>> {
    type Root = llvm::UMinOp;

    fn rewrite(&self, r: &llvm::UMinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max::<T>(rw, op, r.a, r.b, ICmpPredicate::Ult)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, MinMax<llvm::SMaxOp>> {
    type Root = llvm::SMaxOp;

    fn rewrite(&self, r: &llvm::SMaxOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max::<T>(rw, op, r.a, r.b, ICmpPredicate::Sgt)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, MinMax<llvm::SMinOp>> {
    type Root = llvm::SMinOp;

    fn rewrite(&self, r: &llvm::SMinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max::<T>(rw, op, r.a, r.b, ICmpPredicate::Slt)
    }
}

/// 饱和加减：`add` 为加，`signed` 为有符号
fn saturate<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, a: ValueId, b: ValueId, add: bool, signed: bool) -> bool {
    let Some(w) = width::<T>(rw, a) else { return false };
    let mut e = T::emit(rw, op);
    let cc = <T::E<'_, '_, '_> as Isel<'_, '_>>::cc;
    let (Some(x), Some(y)) = (e.get(a), e.get(b)) else { return false };
    let r = if w < 64 {
        // 在 64 位里算准，再夹到 N 位的范围
        let (x, y) = if signed { (x, y) } else { (e.zext(x, w), e.zext(y, w)) };
        let s = if add { e.add(x, y) } else { e.sub(x, y) };
        let (lo, hi) = if signed { (-(1i64 << (w - 1)), (1i64 << (w - 1)) - 1) } else { (0, ((1u64 << w) - 1).cast_signed()) };
        let khi = e.li(hi);
        let klo = e.li(lo);
        let f = e.cmp(s, khi);
        let s = e.select(f, cc(ICmpPredicate::Sgt), khi, s);
        let f = e.cmp(s, klo);
        let s = e.select(f, cc(ICmpPredicate::Slt), klo, s);
        // 回到约定：N 位符号扩展
        e.sext(s, w)
    } else if !signed {
        let s = if add { e.add(x, y) } else { e.sub(x, y) };
        if add {
            // 和 < 加数：进位，取全 1
            let ones = e.li(-1);
            let f = e.cmp(s, x);
            e.select(f, cc(ICmpPredicate::Ult), ones, s)
        } else {
            // 被减数 < 减数：借位，取 0
            let z = e.zero();
            let f = e.cmp(x, y);
            e.select(f, cc(ICmpPredicate::Ult), z, s)
        }
    } else {
        // 溢出（加：a、b 同号且与和异号；减：a、b 异号且与差异号）时取 a 的符号决定的极值：a < 0 为 MIN，否则 MAX
        let s = if add { e.add(x, y) } else { e.sub(x, y) };
        let p = e.xor(x, s);
        let q = if add { e.xor(y, s) } else { e.xor(x, y) };
        let m = e.and(p, q);
        // 极值先算好，比较紧挨着选择
        let sign = e.ashr(x, 63);
        let max = e.li(i64::MAX);
        let ext = e.xor(sign, max);
        let f = e.test(m);
        e.select(f, cc(ICmpPredicate::Slt), ext, s)
    };
    Cast::replace(e.rw(), op, &[r]);
    true
}

/// 饱和加减的四种
struct Sat<O>(PhantomData<O>);

impl<'a, T: IselTarget> Rule<'a> for R<T, Sat<llvm::UAddSat>> {
    type Root = llvm::UAddSat;

    fn rewrite(&self, r: &llvm::UAddSat, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        saturate::<T>(rw, op, r.a, r.b, true, false)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, Sat<llvm::USubSat>> {
    type Root = llvm::USubSat;

    fn rewrite(&self, r: &llvm::USubSat, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        saturate::<T>(rw, op, r.a, r.b, false, false)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, Sat<llvm::SAddSat>> {
    type Root = llvm::SAddSat;

    fn rewrite(&self, r: &llvm::SAddSat, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        saturate::<T>(rw, op, r.a, r.b, true, true)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, Sat<llvm::SSubSat>> {
    type Root = llvm::SSubSat;

    fn rewrite(&self, r: &llvm::SSubSat, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        saturate::<T>(rw, op, r.a, r.b, false, true)
    }
}

/// 登记本文件的规则（目标 `T`）
pub(in super::super) fn register<T: IselTarget>(t: &mut RuleTable) {
    t.add(R::<T, llvm::LifetimeStartOp>::new()).add(R::<T, llvm::LifetimeEndOp>::new());
    t.add(R::<T, llvm::MemcpyOp>::new()).add(R::<T, llvm::MemmoveOp>::new()).add(R::<T, llvm::MemsetOp>::new());
    t.add(R::<T, llvm::CountLeadingZerosOp>::new()).add(R::<T, llvm::CountTrailingZerosOp>::new()).add(R::<T, llvm::CtPopOp>::new());
    t.add(R::<T, llvm::ByteSwapOp>::new()).add(R::<T, llvm::BitReverseOp>::new());
    t.add(R::<T, MinMax<llvm::UMaxOp>>::new()).add(R::<T, MinMax<llvm::UMinOp>>::new());
    t.add(R::<T, MinMax<llvm::SMaxOp>>::new()).add(R::<T, MinMax<llvm::SMinOp>>::new());
    t.add(R::<T, Sat<llvm::UAddSat>>::new()).add(R::<T, Sat<llvm::USubSat>>::new());
    t.add(R::<T, Sat<llvm::SAddSat>>::new()).add(R::<T, Sat<llvm::SSubSat>>::new());
}
