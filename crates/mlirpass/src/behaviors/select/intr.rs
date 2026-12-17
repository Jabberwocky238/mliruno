//! llvm 内建函数的 [`Select`]（与目标无关的展开）。值的约定：窄整数符号扩展到 64 位。
//!
//! - `memcpy` / `memmove`：常量长度不超过 64 字节且是 8 的倍数的展开成 64 位读写（先全读再全写）；`memset` 常量长度、常量字节值、至多 16 次字宽写的就地展开；其余调 C 库的同名函数（同 llc）；`lifetime.*` 删掉（同 LLVM）。
//! - `ctlz`：零扩展后 64 位前导零个数，再减去高出来的 `64 - N` 位；`cttz`：窄的先在第 N 位放一个 1（0 时得 N），
//!   这时源不为 0（[`Isel::ctz_nonzero`]）。
//! - `ctpop`：目标有就用 [`Isel::popcount`]（aarch64 `cnt` + `addv`），否则 SWAR（两位、四位、字节一组相加，再乘 `0x0101…` 取最高字节）。
//! - `bswap` / `bitreverse`：64 位翻转（[`Isel::reverse`]），窄的再算术右移 `64 - N` 位（结果正好符号扩展好）。
//! - `umax` / `umin` / `smax` / `smin`：比较 + 条件选择（符号扩展保持无符号大小关系，窄的也直接比）。
//! - `uadd.sat` / `usub.sat` / `sadd.sat` / `ssub.sat`：比 64 位窄的零 / 符号扩展后在 64 位里算准，再夹到范围内；
//!   64 位的：无符号按进位 / 借位选全 1 / 0，有符号按溢出选 `a` 的符号决定的极值。
//! - 读标志的选择紧跟产生它的比较（常量先物化好）。

use alloc::string::String;

use mlircontext::{OpId, ValueId};
use mlirformat::dialects::llvm::{self, ICmpPredicate};

use super::wide;
use super::{HighBits, Isel, IselTarget, Select, SelectRule};
use crate::consts::ConstQuery;
use crate::{Rewriter, RuleTable};

/// 整数位宽（2..=64）
fn width<'s, 'a: 's, E: Isel<'s, 'a>>(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<u32> {
    E::width_of(rw.ssa().value(v).ty()).filter(|&w| w > 1)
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
fn libc<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, name: &str, args: &[ValueId]) -> bool {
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
fn copy_inline<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, dst: ValueId, src: ValueId, len: ValueId, volatile: &mlircontext::Attribute<'_>) -> bool {
    let Some(n) = e.rw().ssa().const_int(len).and_then(mlircontext::ApInt::as_u64) else { return false };
    if n == 0 || n > INLINE_COPY_BYTES || volatile.as_bool() != Some(false) {
        return false;
    }
    // 不到 8 字节：1 / 2 / 4 字节一次，3 字节两个 2 字节、5..=7 字节两个 4 字节，第二个从 `n - 宽度` 处读写、与第一个重叠
    // （同 LLVM 的 memcpy 展开；原试验开关 MLIRUNO_EXP_SMCPY，转默认并顶替中端的 ODDCPY：见 memory.rs SmallMemcpy）。
    // 目标没有窄读写（narrow_kind 为 None）时照旧调库函数
    if n < 8 {
        let w: u8 = match n {
            1 => 1,
            2 | 3 => 2,
            _ => 4,
        };
        let offs: alloc::vec::Vec<i32> = if n == u64::from(w) { alloc::vec![0] } else { alloc::vec![0, (n - u64::from(w)) as i32] };
        let (Some(src), Some(dst)) = (e.get(src), e.get(dst)) else { return false };
        let mut words = alloc::vec::Vec::with_capacity(offs.len());
        let Some(k) = E::narrow_kind(w) else { return false };
        for &o in &offs {
            let a = e.addr_imm(src, o);
            words.push(e.load(k, &a, false));
        }
        for (&o, v) in offs.iter().zip(words) {
            let a = e.addr_imm(dst, o);
            e.store(k, &a, v);
        }
        e.rw().erase(op);
        return true;
    }
    // 地址取选指令后的值（直接用 llvm 的指针值会留下 unrealized_conversion_cast）
    let (Some(src), Some(dst)) = (e.get(src), e.get(dst)) else { return false };
    let mut offs: alloc::vec::Vec<i32> = (0..n / 8).map(|i| i32::try_from(i * 8).unwrap_or(0)).collect();
    if n % 8 != 0 {
        offs.push(i32::try_from(n - 8).unwrap_or(0));
    }
    let words: alloc::vec::Vec<ValueId> = offs
        .iter()
        .map(|&o| {
            let a = e.addr_imm(src, o);
            e.load(E::word_kind(), &a, false)
        })
        .collect();
    for (&o, w) in offs.iter().zip(words) {
        let a = e.addr_imm(dst, o);
        e.store(E::word_kind(), &a, w);
    }
    e.rw().erase(op);
    true
}

impl<'a> Select<'a> for llvm::MemcpyOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        copy_inline(e, op, r.dst, r.src, r.len, &r.is_volatile) || libc(e, op, "memcpy", &[r.dst, r.src, r.len])
    }
}

impl<'a> Select<'a> for llvm::MemmoveOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        copy_inline(e, op, r.dst, r.src, r.len, &r.is_volatile) || libc(e, op, "memmove", &[r.dst, r.src, r.len])
    }
}

/// `int` 实参只看低字节，符号扩展过的 `i8` 直接传
impl<'a> Select<'a> for llvm::MemsetOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        set_inline(e, op, r.dst, r.val, r.len, &r.is_volatile) || libc(e, op, "memset", &[r.dst, r.val, r.len])
    }
}

/// 常量长度、常量字节值的小 memset 就地展开成至多这么多次字宽写（同 LLVM 的 `MaxStoresPerMemset` = 16）
const INLINE_SET_STORES: u64 = 16;

/// 常量长度 `len`、常量字节 `val` 的小 memset：按字宽写重复字节的常量，不足一字的尾部从 `n - 字宽` 处写、与前一个字重叠；
/// 不到一字时 1 / 2 / 4 字节写（两次重叠）。替换 `op`；不是小常量返回 `false`（miniz compress_block 的 8 / 24 / 32 / 112 字节
/// 表清零原来都调 memset@plt，LLVM 全展开）
fn set_inline<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, dst: ValueId, val: ValueId, len: ValueId, volatile: &mlircontext::Attribute<'_>) -> bool {
    let Some(n) = e.rw().ssa().const_int(len).and_then(mlircontext::ApInt::as_u64) else { return false };
    let Some(b) = e.const_int(val) else { return false };
    let word = u64::from(E::XLEN / 8);
    if n == 0 || n > INLINE_SET_STORES * word || volatile.as_bool() != Some(false) {
        return false;
    }
    let byte = (b as u64) & 0xff;
    let pattern = (0..word).fold(0u64, |acc, _| (acc << 8) | byte);
    let Some(dst) = e.get(dst) else { return false };
    if n < word {
        let w: u8 = match n {
            1 => 1,
            2 | 3 => 2,
            _ => 4,
        };
        let Some(k) = E::narrow_kind(w) else { return false };
        // 窄写只用低 w 字节：常量也按 w 字节（不出 64 位立即数）
        let v = e.li(((1u64 << (8 * u32::from(w))) - 1 & pattern) as i64);
        let offs: alloc::vec::Vec<i32> = if n == u64::from(w) { alloc::vec![0] } else { alloc::vec![0, (n - u64::from(w)) as i32] };
        for o in offs {
            let a = e.addr_imm(dst, o);
            e.store(k, &a, v);
        }
        e.rw().erase(op);
        return true;
    }
    // 字宽 4 字节（RV32）时按 32 位有符号给 li
    let v = e.li(if word == 8 { pattern as i64 } else { i64::from(pattern as u32 as i32) });
    let mut offs: alloc::vec::Vec<i32> = (0..n / word).map(|i| i32::try_from(i * word).unwrap_or(0)).collect();
    if n % word != 0 {
        offs.push(i32::try_from(n - word).unwrap_or(0));
    }
    for o in offs {
        let a = e.addr_imm(dst, o);
        e.store(E::word_kind(), &a, v);
    }
    e.rw().erase(op);
    true
}

impl<'a> Select<'a> for llvm::LifetimeStartOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        e.rw().erase(op);
        true
    }
}

impl<'a> Select<'a> for llvm::LifetimeEndOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        e.rw().erase(op);
        true
    }
}

/// `llvm::CountLeadingZerosOp`（`i128`）
fn wide_ctlz<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::CountLeadingZerosOp) -> bool {
    wide::count_zeros(e, op, r.in_, true)
}

impl<'a> Select<'a> for llvm::CountLeadingZerosOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide_ctlz(e, op, self) {
            return true;
        }
        let r = self;
        let Some(w) = width::<E>(e.rw(), r.in_) else { return false };
        let Some(x) = e.get(r.in_) else { return false };
        // 高位不定义的约定下 32 位直接 `clz w`
        let n = if E::HighBits::ANYEXT && w == 32 {
            e.w32().clz(x)
        } else {
            let z = e.zext(x, w);
            let n = e.clz(z);
            if w < E::XLEN { e.add_imm(n, -i64::from(E::XLEN - w)) } else { n }
        };
        e.replace(op, &[n]);
        true
    }
}

/// `llvm::CountTrailingZerosOp`（`i128`）
fn wide_cttz<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::CountTrailingZerosOp) -> bool {
    wide::count_zeros(e, op, r.in_, false)
}

impl<'a> Select<'a> for llvm::CountTrailingZerosOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide_cttz(e, op, self) {
            return true;
        }
        let r = self;
        let Some(w) = width::<E>(e.rw(), r.in_) else { return false };
        let Some(x) = e.get(r.in_) else { return false };
        let n = if w < E::XLEN {
            let bit = e.li(1i64 << w);
            let x = e.or(x, bit);
            e.ctz_nonzero(x)
        } else {
            e.ctz(x)
        };
        e.replace(op, &[n]);
        true
    }
}

impl<'a> Select<'a> for llvm::CtPopOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let Some(w) = width::<E>(e.rw(), r.in_) else { return false };
        let Some(x) = e.get(r.in_) else { return false };
        let v = e.zext(x, w);
        if let Some(n) = e.popcount(v) {
            e.replace(op, &[n]);
            return true;
        }
        let a = e.lshr(v, 1);
        let a = and_const(e, a, 0x5555_5555_5555_5555);
        let v = e.sub(v, a);
        let a = and_const(e, v, 0x3333_3333_3333_3333);
        let b = e.lshr(v, 2);
        let b = and_const(e, b, 0x3333_3333_3333_3333);
        let v = e.add(a, b);
        let b = e.lshr(v, 4);
        let v = e.add(v, b);
        let v = and_const(e, v, 0x0f0f_0f0f_0f0f_0f0f);
        let h = e.li(0x0101_0101_0101_0101);
        let v = e.mul(v, h);
        let n = e.lshr(v, (E::XLEN - 8) as u8);
        e.replace(op, &[n]);
        true
    }
}

/// 相邻 `s` 位一组对换：`((x >> s) & m) | ((x & m) << s)`（给没有按位翻转指令的目标拼 `bitreverse`）
pub(crate) fn swap_bits<'s, 'a, E: Isel<'s, 'a>>(e: &mut E, x: ValueId, s: u8, m: i64) -> ValueId {
    let a = e.lshr(x, s);
    let a = and_const(e, a, m);
    let b = and_const(e, x, m);
    let b = e.shl(b, s);
    e.or(a, b)
}

/// bswap / bitreverse：64 位翻转后右移回来
fn reverse<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, x: ValueId, bytes: bool) -> bool {
    let Some(w) = width::<E>(e.rw(), x) else { return false };
    let Some(a) = e.get(x) else { return false };
    // 高位不定义的约定下 32 位直接 `rev w` / `rbit w`
    let w32 = E::HighBits::ANYEXT && w == 32;
    let r = if w32 { e.w32().reverse(a, bytes) } else { e.reverse(a, bytes) };
    let Some(r) = r else { return false };
    let r = if w < E::XLEN && !w32 { e.ashr(r, (E::XLEN - w) as u8) } else { r };
    e.replace(op, &[r]);
    true
}

/// `llvm::ByteSwapOp`（`i128`）
fn wide_bswap<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::ByteSwapOp) -> bool {
    wide::reverse(e, op, r.in_, true)
}

impl<'a> Select<'a> for llvm::ByteSwapOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide_bswap(e, op, self) {
            return true;
        }
        let r = self;
        reverse(e, op, r.in_, true)
    }
}

/// `llvm::BitReverseOp`（`i128`）
fn wide_bitreverse<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::BitReverseOp) -> bool {
    wide::reverse(e, op, r.in_, false)
}

impl<'a> Select<'a> for llvm::BitReverseOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide_bitreverse(e, op, self) {
            return true;
        }
        let r = self;
        reverse(e, op, r.in_, false)
    }
}

/// 比较 `a`、`b` 后按 `p` 成立选 `a`，否则 `b`
fn min_max<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, a: ValueId, b: ValueId, p: ICmpPredicate) -> bool {
    let Some(w) = width::<E>(e.rw(), a) else { return false };
    let (Some(x), Some(y)) = (e.get(a), e.get(b)) else { return false };
    let f = if E::HighBits::ANYEXT && w < 32 {
        let (sx, sy) = (e.sext(x, w), e.sext(y, w));
        e.cmp(sx, sy)
    } else {
        if E::HighBits::ANYEXT && w == 32 { e.w32().cmp(x, y) } else { e.cmp(x, y) }
    };
    let r = if E::HighBits::ANYEXT && w <= 32 { e.w32().select(f, E::cc(p), x, y) } else { e.select(f, E::cc(p), x, y) };
    e.replace(op, &[r]);
    true
}


impl<'a> Select<'a> for llvm::UMaxOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        min_max(e, op, r.a, r.b, ICmpPredicate::Ugt)
    }
}

impl<'a> Select<'a> for llvm::UMinOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        min_max(e, op, r.a, r.b, ICmpPredicate::Ult)
    }
}

impl<'a> Select<'a> for llvm::SMaxOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        min_max(e, op, r.a, r.b, ICmpPredicate::Sgt)
    }
}

impl<'a> Select<'a> for llvm::SMinOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        min_max(e, op, r.a, r.b, ICmpPredicate::Slt)
    }
}

/// 饱和加减：`add` 为加，`signed` 为有符号
fn saturate<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, a: ValueId, b: ValueId, add: bool, signed: bool) -> bool {
    let Some(w) = width::<E>(e.rw(), a) else { return false };
    let cc = E::cc;
    let (Some(x), Some(y)) = (e.get(a), e.get(b)) else { return false };
    // 高位不定义的约定下 32 位的直接在 32 位里算（aarch64 `w` 形式）：同整宽，省掉扩展与两头夹
    if E::HighBits::ANYEXT && w == 32 {
        let r = full_sat(&mut e.w32(), x, y, add, signed, 32);
        e.replace(op, &[r]);
        return true;
    }
    let r = if w < E::XLEN {
        // 在 64 位里算准，再夹到 N 位的范围
        let (x, y) = match (signed, E::HighBits::ANYEXT && w <= 32) {
            (false, _) => (e.zext(x, w), e.zext(y, w)),
            (true, true) => (e.sext(x, w), e.sext(y, w)),
            (true, false) => (x, y),
        };
        let s = if add { e.add(x, y) } else { e.sub(x, y) };
        let (lo, hi) = if signed { (-(1i64 << (w - 1)), (1i64 << (w - 1)) - 1) } else { (0, ((1u64 << w) - 1).cast_signed()) };
        // 无符号加只会超上界、无符号减只会低于 0：只夹一边
        let s = if signed || add {
            let khi = e.li(hi);
            let f = e.cmp(s, khi);
            e.select(f, cc(ICmpPredicate::Sgt), khi, s)
        } else {
            s
        };
        let s = if signed || !add {
            let klo = e.li(lo);
            let f = e.cmp(s, klo);
            e.select(f, cc(ICmpPredicate::Slt), klo, s)
        } else {
            s
        };
        // 回到约定：N 位符号扩展（高位不定义的约定下不用）
        if E::HighBits::ANYEXT && w <= 32 { s } else { e.sext(s, w) }
    } else {
        full_sat(e, x, y, add, signed, E::XLEN)
    };
    e.replace(op, &[r]);
    true
}

/// 整宽（`bits` 位，`e` 的整数原语就是这么宽）的饱和加减
fn full_sat<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId, add: bool, signed: bool, bits: u32) -> ValueId {
    let cc = E::cc;
    // 加减本身给出进位 / 借位：`adds` + `csinv … lo`、`subs` + `csel zr … lo`（同 LLVM）
    if !signed && let Some((s, f)) = e.add_flags(x, y, !add) {
        return if add {
            let ones = e.li(-1);
            e.select(f, cc(ICmpPredicate::Uge), ones, s)
        } else {
            let z = e.zero();
            e.select(f, cc(ICmpPredicate::Ult), z, s)
        };
    }
    if !signed {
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
        let sign = e.ashr(x, (bits - 1) as u8);
        let max = e.li(((1u64 << (bits - 1)) - 1).cast_signed());
        let ext = e.xor(sign, max);
        let f = e.test(m);
        e.select(f, cc(ICmpPredicate::Slt), ext, s)
    }
}


/// `uadd.sat`（`i128`）：带进位加，进位出（高半相加溢出或加低半进位后溢出）时两半都取全 1
fn wide_uadd_sat<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::UAddSat) -> bool {
    if !wide::wide_result::<E>(e.rw(), op) {
        return false;
    }
    let Some(((a0, a1), (b0, b1))) = wide::operands(e, r.a, r.b) else { return false };
    let lo_cc = wide::cc(e).2;
    let lo = e.add(a0, b0);
    let f = e.cmp(lo, a0);
    let c0 = e.setcc(f, lo_cc);
    let h = e.add(a1, b1);
    let f = e.cmp(h, a1);
    let c1 = e.setcc(f, lo_cc);
    let hi = e.add(h, c0);
    let f = e.cmp(hi, h);
    let c2 = e.setcc(f, lo_cc);
    let c = e.or(c1, c2);
    let m = e.neg(c);
    let lo = e.or(lo, m);
    let hi = e.or(hi, m);
    wide::done(e, op, lo, hi)
}

/// `usub.sat`（`i128`）：带借位减，借位出（高半相减借位，或减去低半的借位时再借位）时两半都取 0
/// （rust-analyzer hir-ty 的 exec_intrinsic；同 [`wide_uadd_sat`]）
fn wide_usub_sat<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::USubSat) -> bool {
    if !wide::wide_result::<E>(e.rw(), op) {
        return false;
    }
    let Some(((a0, a1), (b0, b1))) = wide::operands(e, r.a, r.b) else { return false };
    let lo_cc = wide::cc(e).2;
    // 低半：a0 < b0 时借位
    let lo = e.sub(a0, b0);
    let f = e.cmp(a0, b0);
    let c0 = e.setcc(f, lo_cc);
    // 高半：a1 < b1 借位；再减低半的借位，h < c0 时又借位
    let h = e.sub(a1, b1);
    let f = e.cmp(a1, b1);
    let c1 = e.setcc(f, lo_cc);
    let hi = e.sub(h, c0);
    let f = e.cmp(h, c0);
    let c2 = e.setcc(f, lo_cc);
    let c = e.or(c1, c2);
    // 借位出：掩码 c - 1 为 0，两半清零；否则全 1，原样
    let one = e.li(1);
    let m = e.sub(c, one);
    let lo = e.and(lo, m);
    let hi = e.and(hi, m);
    wide::done(e, op, lo, hi)
}

impl<'a> Select<'a> for llvm::UAddSat {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        if wide_uadd_sat(e, op, r) {
            return true;
        }
        saturate(e, op, r.a, r.b, true, false)
    }
}

impl<'a> Select<'a> for llvm::USubSat {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        if wide_usub_sat(e, op, r) {
            return true;
        }
        saturate(e, op, r.a, r.b, false, false)
    }
}

impl<'a> Select<'a> for llvm::SAddSat {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        saturate(e, op, r.a, r.b, true, true)
    }
}

impl<'a> Select<'a> for llvm::SSubSat {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        saturate(e, op, r.a, r.b, false, true)
    }
}

/// 登记本文件的规则（目标 `T`）
pub(crate) fn register<T: IselTarget>(t: &mut RuleTable, target: T) {
    t.add(SelectRule::<T, llvm::LifetimeStartOp>::new(target)).add(SelectRule::<T, llvm::LifetimeEndOp>::new(target));
    t.add(SelectRule::<T, llvm::MemcpyOp>::new(target)).add(SelectRule::<T, llvm::MemmoveOp>::new(target)).add(SelectRule::<T, llvm::MemsetOp>::new(target));
    t.add(SelectRule::<T, llvm::CountLeadingZerosOp>::new(target)).add(SelectRule::<T, llvm::CountTrailingZerosOp>::new(target)).add(SelectRule::<T, llvm::CtPopOp>::new(target));
    t.add(SelectRule::<T, llvm::ByteSwapOp>::new(target)).add(SelectRule::<T, llvm::BitReverseOp>::new(target));
    t.add(SelectRule::<T, llvm::UMaxOp>::new(target)).add(SelectRule::<T, llvm::UMinOp>::new(target));
    t.add(SelectRule::<T, llvm::SMaxOp>::new(target)).add(SelectRule::<T, llvm::SMinOp>::new(target));
    t.add(SelectRule::<T, llvm::UAddSat>::new(target)).add(SelectRule::<T, llvm::USubSat>::new(target));
    t.add(SelectRule::<T, llvm::SAddSat>::new(target)).add(SelectRule::<T, llvm::SSubSat>::new(target));
}
