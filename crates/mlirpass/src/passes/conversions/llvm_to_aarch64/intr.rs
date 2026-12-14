//! llvm 内建函数的选指令规则（不归别的文件的）。不是 pass。值的约定见 `emit.rs`（窄整数符号扩展到 64 位）。
//!
//! - `memcpy` / `memmove` / `memset`：调 C 库的同名函数（同 llc 在长度不是小常量时的做法）。
//! - `ctlz`：零扩展后 `clz`，再减去高出来的 `64 - N` 位；`cttz`：`rbit` 后 `clz`（窄的先在第 N 位放一个 1，0 时得 N）。
//! - `ctpop`：SWAR（两位、四位、字节一组相加，再乘 `0x0101…` 取最高字节；没有用 NEON 的 `cnt`）。
//! - `bswap` / `bitreverse`：64 位的 `rev` / `rbit`，窄的再算术右移 `64 - N` 位（结果正好符号扩展好）。
//! - `umax` / `umin` / `smax` / `smin`：`cmp` + `csel`（符号扩展保持无符号大小关系，窄的也直接比）。
//! - `uadd.sat` / `usub.sat` / `sadd.sat` / `ssub.sat`：比 64 位窄的零 / 符号扩展后在 64 位里算准，再夹到范围内；
//!   64 位的：无符号按进位 / 借位选全 1 / 0，有符号按溢出位选 `a` 的符号决定的极值。
//! - `fabs`：`fabs`；`maxnum` / `minnum`：`fmaxnm` / `fminnm`。
//! - `llvm.aarch64.neon.pmull64(i64, i64)`：两个源各 `fmov d, x` 后 `pmull`；结果是 `vector<16xi8>`（同 LLVM）就是那个 q 寄存器，
//!   是 `i128` 时低半 `fmov x, d`、高半 `ext #8` 后 `fmov x, d`，放一对 `x`。

use alloc::string::String;

use mlircontext::{OpId, ValueId};
use mlirformat::dialects::aarch64::{self, Cond, FloatReg, FpSize, Fpr};
use mlirformat::dialects::llvm;

use super::super::isel::Isel as _;
use super::super::Cast;
use super::ctrl::{Conv, emit_call};
use super::emit::{Class, Emit, XV};
use crate::{Rewriter, Rule, RuleTable};

// 条件码：无符号小于 / 大于，有符号小于 / 大于
const LO: u8 = 3;
const HI: u8 = 8;
const LT: u8 = 11;
const GT: u8 = 12;

/// 整数位宽（2..=64）
fn width(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<u32> {
    Class::of(rw.ssa().value(v).ty()).and_then(Class::width).filter(|&w| w > 1)
}

/// `cond` 成立取 `a`，否则 `b`
fn csel(e: &mut Emit<'_, '_, '_>, a: ValueId, b: ValueId, flags: ValueId, cond: u8) -> ValueId {
    e.v(&aarch64::Csel { rn: a, rm: b, flags, rd: XV, cond: Cond(cond), ..Default::default() })
}

/// 调 C 库函数 `name(args…)`（返回值丢掉），替换 `op`
fn libc(rw: &mut Rewriter<'_, '_>, op: OpId, name: &str, args: &[ValueId]) -> bool {
    let mut e = Emit::new(rw, op);
    if emit_call(&mut e, Ok(String::from(name)), args, &Conv::default(), &[]).is_none() {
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

/// 64 位的 `clz`
fn clz(e: &mut Emit<'_, '_, '_>, x: ValueId) -> ValueId {
    e.v(&aarch64::Clz { rn: x, rd: XV, ..Default::default() })
}

/// 64 位的 `rbit`
fn rbit(e: &mut Emit<'_, '_, '_>, x: ValueId) -> ValueId {
    e.v(&aarch64::Rbit { rn: x, rd: XV, ..Default::default() })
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
        let x = if w < 64 {
            let bit = e.li(1i64 << w);
            e.or(x, bit)
        } else {
            x
        };
        let b = rbit(&mut e, x);
        let n = clz(&mut e, b);
        Cast::replace(e.rw, op, &[n]);
        true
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
        let a = e.and_imm(a, 0x5555_5555_5555_5555);
        let v = e.sub(v, a);
        let a = e.and_imm(v, 0x3333_3333_3333_3333);
        let b = e.lshr(v, 2);
        let b = e.and_imm(b, 0x3333_3333_3333_3333);
        let v = e.add(a, b);
        let b = e.lshr(v, 4);
        let v = e.add(v, b);
        let v = e.and_imm(v, 0x0f0f_0f0f_0f0f_0f0f);
        let h = e.li(0x0101_0101_0101_0101);
        let v = e.mul(v, h);
        let n = e.lshr(v, 56);
        Cast::replace(e.rw, op, &[n]);
        true
    }
}

/// llvm.intr.bswap / llvm.intr.bitreverse：64 位翻转后右移回来
fn reverse(rw: &mut Rewriter<'_, '_>, op: OpId, x: ValueId, bytes: bool) -> bool {
    let Some(w) = width(rw, x) else { return false };
    let mut e = Emit::new(rw, op);
    let Some(a) = e.get(x) else { return false };
    let r = if bytes { e.v(&aarch64::Rev { rn: a, rd: XV, ..Default::default() }) } else { rbit(&mut e, a) };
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
    let r = csel(&mut e, x, y, f, cond);
    Cast::replace(e.rw, op, &[r]);
    true
}

struct UMax;

impl<'a> Rule<'a> for UMax {
    type Root = llvm::UMaxOp;

    fn rewrite(&self, r: &llvm::UMaxOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max(rw, op, r.a, r.b, HI)
    }
}

struct UMin;

impl<'a> Rule<'a> for UMin {
    type Root = llvm::UMinOp;

    fn rewrite(&self, r: &llvm::UMinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max(rw, op, r.a, r.b, LO)
    }
}

struct SMax;

impl<'a> Rule<'a> for SMax {
    type Root = llvm::SMaxOp;

    fn rewrite(&self, r: &llvm::SMaxOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max(rw, op, r.a, r.b, GT)
    }
}

struct SMin;

impl<'a> Rule<'a> for SMin {
    type Root = llvm::SMinOp;

    fn rewrite(&self, r: &llvm::SMinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        min_max(rw, op, r.a, r.b, LT)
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
        let f = e.cmp(s, khi);
        let s = csel(&mut e, khi, s, f, GT);
        let klo = e.li(lo);
        let f = e.cmp(s, klo);
        let s = csel(&mut e, klo, s, f, LT);
        // 回到约定：N 位符号扩展
        e.sext(s, w)
    } else if !signed {
        let s = if add { e.add(x, y) } else { e.sub(x, y) };
        if add {
            // 和 < 加数：进位，取全 1
            let f = e.cmp(s, x);
            let ones = e.li(-1);
            csel(&mut e, ones, s, f, LO)
        } else {
            // 被减数 < 减数：借位，取 0
            let f = e.cmp(x, y);
            let z = e.zero();
            csel(&mut e, z, s, f, LO)
        }
    } else {
        // 溢出（加：a、b 同号且与和异号；减：a、b 异号且与差异号）时取 a 的符号决定的极值：a < 0 为 MIN，否则 MAX
        let s = if add { e.add(x, y) } else { e.sub(x, y) };
        let p = e.xor(x, s);
        let q = if add { e.xor(y, s) } else { e.xor(x, y) };
        let m = e.and(p, q);
        let z = e.zero();
        let f = e.cmp(m, z);
        let sign = e.ashr(x, 63);
        let max = e.li(i64::MAX);
        let ext = e.xor(sign, max);
        csel(&mut e, ext, s, f, LT)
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

/// 浮点类的大小；不是 f32 / f64 时为 `None`
fn fp(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<FloatReg> {
    Class::of(rw.ssa().value(v).ty()).and_then(Class::fp).map(|size| FloatReg { size, num: None })
}

struct FAbs;

impl<'a> Rule<'a> for FAbs {
    type Root = llvm::FAbsOp;

    fn rewrite(&self, r: &llvm::FAbsOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(rd) = fp(rw, r.in_) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(x) = e.get(r.in_) else { return false };
        let v = e.v(&aarch64::Fabs { rn: x, rd, ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

struct MaxNum;

impl<'a> Rule<'a> for MaxNum {
    type Root = llvm::MaxNumOp;

    fn rewrite(&self, r: &llvm::MaxNumOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(rd) = fp(rw, r.a) else { return false };
        let mut e = Emit::new(rw, op);
        let (Some(x), Some(y)) = (e.get(r.a), e.get(r.b)) else { return false };
        let v = e.v(&aarch64::Fmaxnm { rn: x, rm: y, rd, ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

struct MinNum;

impl<'a> Rule<'a> for MinNum {
    type Root = llvm::MinNumOp;

    fn rewrite(&self, r: &llvm::MinNumOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(rd) = fp(rw, r.a) else { return false };
        let mut e = Emit::new(rw, op);
        let (Some(x), Some(y)) = (e.get(r.a), e.get(r.b)) else { return false };
        let v = e.v(&aarch64::Fminnm { rn: x, rm: y, rd, ..Default::default() });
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

struct Pmull64;

impl<'a> Rule<'a> for Pmull64 {
    type Root = llvm::CallIntrinsicOp;

    fn rewrite(&self, r: &llvm::CallIntrinsicOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !matches!(&r.intrin, mlircontext::Attribute::Str { lit, .. } if &**lit == "llvm.aarch64.neon.pmull64") || r.args.len() != 2 {
            return false;
        }
        let d = Fpr { size: FpSize::D, num: None };
        let mut e = Emit::new(rw, op);
        let (Some(a), Some(b)) = (e.get(r.args[0]), e.get(r.args[1])) else { return false };
        let a = e.v(&aarch64::FmovToFp { rn: a, rd: d, wide: true });
        let b = e.v(&aarch64::FmovToFp { rn: b, rd: d, wide: true });
        let p = e.v(&aarch64::Pmull { rn: a, rm: b, rd: aarch64::V1q::default(), ..Default::default() });
        // LLVM 的签名是 `<16 x i8>`（向量放一个 q 寄存器）；`i128` 的放一对 x
        if !r.results.first().is_some_and(super::emit::is_wide) {
            Cast::replace(e.rw, op, &[p]);
            return true;
        }
        let lo = e.v(&aarch64::FmovToGp { rn: p, rd: XV, from: FpSize::D });
        let hi = e.v(&aarch64::ExtV { rn: p, rm: p, imm: mlirformat::UImm::<4>(8), rd: aarch64::VBytes::Q, ..Default::default() });
        let hi = e.v(&aarch64::FmovToGp { rn: hi, rd: XV, from: FpSize::D });
        Cast::replace_many(e.rw, op, &[lo, hi]);
        true
    }
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(LifetimeStart).add(LifetimeEnd);
    t.add(Memcpy).add(Memmove).add(Memset);
    t.add(Ctlz).add(Cttz).add(Ctpop).add(Bswap).add(Bitreverse);
    t.add(UMax).add(UMin).add(SMax).add(SMin);
    t.add(UAddSat).add(USubSat).add(SAddSat).add(SSubSat);
    t.add(FAbs).add(MaxNum).add(MinNum);
    t.add(Pmull64);
}
