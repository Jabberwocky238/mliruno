//! llvm 内建函数的选指令规则（不归别的文件的）。不是 pass。值的约定见 `emit.rs`（窄整数符号扩展到 64 位）。
//! 只用 x86-64 基线指令（不假定 `lzcnt` / `tzcnt` / `popcnt`）。
//!
//! - `memcpy` / `memmove` / `memset`：调 C 库的同名函数（同 llc 在长度不是小常量时的做法）。
//! - `ctlz`：零扩展后 `bsr` 得最高位的位置（源为零时 ZF = 1，`cmove` 换成 -1），`63 - 位置`，再减去高出来的 `64 - N` 位；
//!   `cttz`：`bsf`（窄的先在第 N 位放一个 1，0 时得 N；64 位的源为零时 `cmove` 换成 64）。
//! - `ctpop`：SWAR（两位、四位、字节一组相加，再乘 `0x0101…` 取最高字节）。
//! - `bswap`：64 位 `bswap`；`bitreverse`：`bswap` 后字节内按 4 / 2 / 1 位对换；窄的再算术右移 `64 - N` 位（结果正好符号扩展好）。
//! - `umax` / `umin` / `smax` / `smin`：`cmp` + `cmov`（符号扩展保持无符号大小关系，窄的也直接比）。
//! - `uadd.sat` / `usub.sat` / `sadd.sat` / `ssub.sat`：比 64 位窄的零 / 符号扩展后在 64 位里算准，再夹到范围内；
//!   64 位的：无符号按进位 / 借位选全 1 / 0，有符号按溢出选 `a` 的符号决定的极值。
//! - `fabs`：与掩码相与清符号位。`maxnum` / `minnum` 的 NaN 规则与 `maxsd` / `minsd` 不同，还没做（规则不匹配）。
//! - 标志不进寄存器分配：读标志的 `cmov` 与产生它的指令之间只放 `mov`。

use alloc::string::String;

use mlircontext::{OpId, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::dialects::x86;

use super::super::isel::Isel as _;
use super::super::Cast;
use super::ctrl::emit_call;
use super::emit::{CC_A, CC_B, CC_E, CC_G, CC_L, Class, Emit, VV, XV};
use crate::{Rewriter, Rule, RuleTable};

/// 整数位宽（2..=64）
fn width(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<u32> {
    Class::of(rw.ssa().value(v).ty()).and_then(Class::width).filter(|&w| w > 1)
}

/// 调 C 库函数 `name(args…)`（返回值丢掉），替换 `op`
fn libc(rw: &mut Rewriter<'_, '_>, op: OpId, name: &str, args: &[ValueId]) -> bool {
    let mut e = Emit::new(rw, op);
    if emit_call(&mut e, Ok(String::from(name)), args, None, &[]).is_none() {
        return false;
    }
    e.rw.erase(op);
    true
}

/// llvm.intr.memcpy
struct Memcpy;

impl<'a> Rule<'a> for Memcpy {
    type Root = llvm::MemcpyOp;

    fn rewrite(&self, r: &llvm::MemcpyOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        libc(rw, op, "memcpy", &[r.dst, r.src, r.len])
    }
}

/// llvm.intr.memmove
struct Memmove;

impl<'a> Rule<'a> for Memmove {
    type Root = llvm::MemmoveOp;

    fn rewrite(&self, r: &llvm::MemmoveOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        libc(rw, op, "memmove", &[r.dst, r.src, r.len])
    }
}

/// llvm.intr.memset（`int` 实参只看低字节，符号扩展过的 `i8` 直接传）
struct Memset;

impl<'a> Rule<'a> for Memset {
    type Root = llvm::MemsetOp;

    fn rewrite(&self, r: &llvm::MemsetOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        libc(rw, op, "memset", &[r.dst, r.val, r.len])
    }
}

/// 64 位的前导零个数（源为 0 时 64）
pub(super) fn clz(e: &mut Emit<'_, '_, '_>, x: ValueId) -> ValueId {
    let b = e.op(&x86::BsrRr { src1: x, src2: x, dst: XV, ..Default::default() });
    let (pos, zf) = (e.rw.ssa().op(b).result(0), e.rw.ssa().op(b).result(1));
    let m1 = e.li(-1);
    let pos = e.select(zf, CC_E, m1, pos);
    let k = e.li(63);
    e.sub(k, pos)
}

/// 64 位的尾随零个数（源为 0 时 64）
pub(super) fn ctz(e: &mut Emit<'_, '_, '_>, x: ValueId) -> ValueId {
    let b = e.op(&x86::BsfRr { src1: x, src2: x, dst: XV, ..Default::default() });
    let (pos, zf) = (e.rw.ssa().op(b).result(0), e.rw.ssa().op(b).result(1));
    let k = e.li(64);
    e.select(zf, CC_E, k, pos)
}

/// llvm.intr.ctlz
struct Ctlz;

impl<'a> Rule<'a> for Ctlz {
    type Root = llvm::CountLeadingZerosOp;

    fn rewrite(&self, r: &llvm::CountLeadingZerosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = width(rw, r.in_) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(x) = e.get(r.in_) else { return false };
        let z = e.zext(x, w);
        let n = clz(&mut e, z);
        let n = if w < 64 { e.add_imm(n, -i64::from(64 - w)) } else { n };
        Cast::replace(e.rw, op, &[n]);
        true
    }
}

/// llvm.intr.cttz
struct Cttz;

impl<'a> Rule<'a> for Cttz {
    type Root = llvm::CountTrailingZerosOp;

    fn rewrite(&self, r: &llvm::CountTrailingZerosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = width(rw, r.in_) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(x) = e.get(r.in_) else { return false };
        let n = if w < 64 {
            let bit = e.li(1i64 << w);
            let x = e.or(x, bit);
            e.v(&x86::BsfRr { src1: x, src2: x, dst: XV, ..Default::default() })
        } else {
            ctz(&mut e, x)
        };
        Cast::replace(e.rw, op, &[n]);
        true
    }
}

/// `a & c`（`c` 任意 64 位常量）
fn and_k(e: &mut Emit<'_, '_, '_>, a: ValueId, c: i64) -> ValueId {
    if super::emit::imm32(c) {
        e.and_imm(a, c as u64)
    } else {
        let k = e.li(c);
        e.and(a, k)
    }
}

/// llvm.intr.ctpop
struct Ctpop;

impl<'a> Rule<'a> for Ctpop {
    type Root = llvm::CtPopOp;

    fn rewrite(&self, r: &llvm::CtPopOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = width(rw, r.in_) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(x) = e.get(r.in_) else { return false };
        let v = e.zext(x, w);
        let a = e.lshr(v, 1);
        let a = and_k(&mut e, a, 0x5555_5555_5555_5555);
        let v = e.sub(v, a);
        let a = and_k(&mut e, v, 0x3333_3333_3333_3333);
        let b = e.lshr(v, 2);
        let b = and_k(&mut e, b, 0x3333_3333_3333_3333);
        let v = e.add(a, b);
        let b = e.lshr(v, 4);
        let v = e.add(v, b);
        let v = and_k(&mut e, v, 0x0f0f_0f0f_0f0f_0f0f);
        let h = e.li(0x0101_0101_0101_0101);
        let v = e.mul(v, h);
        let n = e.lshr(v, 56);
        Cast::replace(e.rw, op, &[n]);
        true
    }
}

/// 相邻 `s` 位一组对换：`((x >> s) & m) | ((x & m) << s)`
fn swap_bits(e: &mut Emit<'_, '_, '_>, x: ValueId, s: u8, m: i64) -> ValueId {
    let a = e.lshr(x, s);
    let a = and_k(e, a, m);
    let b = and_k(e, x, m);
    let b = e.shl(b, s);
    e.or(a, b)
}

/// llvm.intr.bswap / llvm.intr.bitreverse：64 位翻转后右移回来
fn reverse(rw: &mut Rewriter<'_, '_>, op: OpId, x: ValueId, bytes: bool) -> bool {
    let Some(w) = width(rw, x) else { return false };
    let mut e = Emit::new(rw, op);
    let Some(a) = e.get(x) else { return false };
    let mut r = e.v(&x86::BswapR { src1: a, dst: XV, ..Default::default() });
    if !bytes {
        r = swap_bits(&mut e, r, 4, 0x0f0f_0f0f_0f0f_0f0f);
        r = swap_bits(&mut e, r, 2, 0x3333_3333_3333_3333);
        r = swap_bits(&mut e, r, 1, 0x5555_5555_5555_5555);
    }
    let r = if w < 64 { e.ashr(r, (64 - w) as u8) } else { r };
    Cast::replace(e.rw, op, &[r]);
    true
}

struct Bswap;

impl<'a> Rule<'a> for Bswap {
    type Root = llvm::ByteSwapOp;

    fn rewrite(&self, r: &llvm::ByteSwapOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reverse(rw, op, r.in_, true)
    }
}

struct Bitreverse;

impl<'a> Rule<'a> for Bitreverse {
    type Root = llvm::BitReverseOp;

    fn rewrite(&self, r: &llvm::BitReverseOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reverse(rw, op, r.in_, false)
    }
}

/// `cmp a, b` 后按 `cond` 选 `a`，否则 `b`
fn min_max(rw: &mut Rewriter<'_, '_>, op: OpId, a: ValueId, b: ValueId, cond: u8) -> bool {
    if width(rw, a).is_none() {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let (Some(x), Some(y)) = (e.get(a), e.get(b)) else { return false };
    let f = e.cmp(x, y);
    let r = e.select(f, cond, x, y);
    Cast::replace(e.rw, op, &[r]);
    true
}

struct UMax;

impl<'a> Rule<'a> for UMax {
    type Root = llvm::UMaxOp;

    fn rewrite(&self, r: &llvm::UMaxOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max(rw, op, r.a, r.b, CC_A)
    }
}

struct UMin;

impl<'a> Rule<'a> for UMin {
    type Root = llvm::UMinOp;

    fn rewrite(&self, r: &llvm::UMinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max(rw, op, r.a, r.b, CC_B)
    }
}

struct SMax;

impl<'a> Rule<'a> for SMax {
    type Root = llvm::SMaxOp;

    fn rewrite(&self, r: &llvm::SMaxOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max(rw, op, r.a, r.b, CC_G)
    }
}

struct SMin;

impl<'a> Rule<'a> for SMin {
    type Root = llvm::SMinOp;

    fn rewrite(&self, r: &llvm::SMinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max(rw, op, r.a, r.b, CC_L)
    }
}

/// 饱和加减：`add` 为加，`signed` 为有符号
fn saturate(rw: &mut Rewriter<'_, '_>, op: OpId, a: ValueId, b: ValueId, add: bool, signed: bool) -> bool {
    let Some(w) = width(rw, a) else { return false };
    let mut e = Emit::new(rw, op);
    let (Some(x), Some(y)) = (e.get(a), e.get(b)) else { return false };
    let r = if w < 64 {
        // 在 64 位里算准，再夹到 N 位的范围
        let (x, y) = if signed { (x, y) } else { (e.zext(x, w), e.zext(y, w)) };
        let s = if add { e.add(x, y) } else { e.sub(x, y) };
        let (lo, hi) = if signed { (-(1i64 << (w - 1)), (1i64 << (w - 1)) - 1) } else { (0, ((1u64 << w) - 1) as i64) };
        let khi = e.li(hi);
        let klo = e.li(lo);
        let f = e.cmp(s, khi);
        let s = e.select(f, CC_G, khi, s);
        let f = e.cmp(s, klo);
        let s = e.select(f, CC_L, klo, s);
        // 回到约定：N 位符号扩展
        e.sext(s, w)
    } else if !signed {
        let s = if add { e.add(x, y) } else { e.sub(x, y) };
        if add {
            // 和 < 加数：进位，取全 1
            let ones = e.li(-1);
            let f = e.cmp(s, x);
            e.select(f, CC_B, ones, s)
        } else {
            // 被减数 < 减数：借位，取 0
            let z = e.li(0);
            let f = e.cmp(x, y);
            e.select(f, CC_B, z, s)
        }
    } else {
        // 溢出（加：a、b 同号且与和异号；减：a、b 异号且与差异号）时取 a 的符号决定的极值：a < 0 为 MIN，否则 MAX
        let s = if add { e.add(x, y) } else { e.sub(x, y) };
        let p = e.xor(x, s);
        let q = if add { e.xor(y, s) } else { e.xor(x, y) };
        let m = e.and(p, q);
        // 极值先算好（移位、异或改标志），比较紧挨着 `cmov`
        let sign = e.ashr(x, 63);
        let max = e.li(i64::MAX);
        let ext = e.xor(sign, max);
        let f = e.test(m);
        e.select(f, super::emit::CC_S, ext, s)
    };
    Cast::replace(e.rw, op, &[r]);
    true
}

struct UAddSat;

impl<'a> Rule<'a> for UAddSat {
    type Root = llvm::UAddSat;

    fn rewrite(&self, r: &llvm::UAddSat, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        saturate(rw, op, r.a, r.b, true, false)
    }
}

struct USubSat;

impl<'a> Rule<'a> for USubSat {
    type Root = llvm::USubSat;

    fn rewrite(&self, r: &llvm::USubSat, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        saturate(rw, op, r.a, r.b, false, false)
    }
}

struct SAddSat;

impl<'a> Rule<'a> for SAddSat {
    type Root = llvm::SAddSat;

    fn rewrite(&self, r: &llvm::SAddSat, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        saturate(rw, op, r.a, r.b, true, true)
    }
}

struct SSubSat;

impl<'a> Rule<'a> for SSubSat {
    type Root = llvm::SSubSat;

    fn rewrite(&self, r: &llvm::SSubSat, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        saturate(rw, op, r.a, r.b, false, true)
    }
}

/// llvm.intr.fabs：清符号位
struct FAbs;

impl<'a> Rule<'a> for FAbs {
    type Root = llvm::FAbsOp;

    fn rewrite(&self, r: &llvm::FAbsOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = Class::of(rw.ssa().value(r.in_).ty()).filter(|c| c.is_float()) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(x) = e.get(r.in_) else { return false };
        let mask = if c == Class::F32 { 0x7fff_ffff } else { i64::MAX };
        let m = super::super::isel::FIsel::fbits(&mut e, c == Class::F64, mask);
        let v = e.v(&x86::AndpsRr { src1: x, src2: m, dst: VV, ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.intr.lifetime.start：只给栈着色用，选指令时删掉（同 LLVM）
struct LifetimeStart;

impl<'a> Rule<'a> for LifetimeStart {
    type Root = llvm::LifetimeStartOp;

    fn rewrite(&self, _: &llvm::LifetimeStartOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        rw.erase(op);
        true
    }
}

/// llvm.intr.lifetime.end：同上
struct LifetimeEnd;

impl<'a> Rule<'a> for LifetimeEnd {
    type Root = llvm::LifetimeEndOp;

    fn rewrite(&self, _: &llvm::LifetimeEndOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        rw.erase(op);
        true
    }
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(LifetimeStart).add(LifetimeEnd);
    t.add(Memcpy).add(Memmove).add(Memset);
    t.add(Ctlz).add(Cttz).add(Ctpop).add(Bswap).add(Bitreverse);
    t.add(UMax).add(UMin).add(SMax).add(SMin);
    t.add(UAddSat).add(USubSat).add(SAddSat).add(SSubSat);
    t.add(FAbs);
}
