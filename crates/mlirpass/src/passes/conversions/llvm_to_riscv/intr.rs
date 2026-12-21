//! 不归别的文件的 llvm 内建函数的选指令规则。不是 pass。没有 Zbb 时同 llc 在 RV32IMAFDC / RV64GC 上展开：
//!
//! - `lifetime.start` / `lifetime.end`：删掉；`freeze`：原值。
//! - `abs`：`(x ^ s) - s`，`s` 为符号位铺满；两倍 XLEN 宽的按一对减。
//! - `ctpop`：SWAR（两位、四位、字节一组相加，再乘 `0x0101…` 取最高字节）；`ctlz`：把最高的 1 往右铺满后数 0；
//!   `cttz`：`(x & -x) - 1` 的 1 的个数（窄的先在第 N 位放一个 1，0 时得 N）。两倍 XLEN 宽的：两半各算、按高 / 低半是不是 0 拼起来。
//! - `bswap`：逐字节移位、屏蔽、或起来；两倍 XLEN 宽的：两半各换、再对调。`bitreverse`：一位、两位、四位一组对调再 `bswap`。
//! - `ptrmask`：`and`；`is.fpclass`：`fclass` 与换算过的类别掩码相与。
//! - `fshl` / `fshr`：两次移位或起来，移位量取模 N（另一边先多移一位，不出现移 N 位）；两倍 XLEN 宽的见 `wide.rs`。
//! - `fabs` / `copysign`：`fsgnjx` / `fsgnj`；`sqrt`：`fsqrt`；`fmuladd` / `fma`：`fmadd`（同 llc，`fmuladd` 融合）。
//! - `sadd.sat` / `ssub.sat` / `uadd.sat` / `usub.sat`（不超过 XLEN 的）：无分支。比 XLEN 窄的在 XLEN 里算准再夹到范围内；
//!   与 XLEN 等宽的：有符号的按溢出位在结果与 `a` 的符号决定的极值间选，无符号的按进位 / 借位铺满后或 / 与。
//! - `memset` / `memcpy` / `memmove`（含 `.inline`）：调 C 库的同名函数（长度是两倍 XLEN 宽的整数时取低半：`size_t` 与 XLEN 等宽）。

use crate::passes::RvXlen;
use mlircontext::{OpId, Type, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::dialects::riscv::{self, Xlen};

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::Attribute;

use crate::passes::conversions::Cast;
use mlirformat::dialects::riscv::RiscvPsabi;
use super::ctrl::call;
use super::emit::{Class, Emit, wide};
use crate::{Rewriter, Rule, RuleTable};

/// 窄整数（不超过 XLEN）的位宽
fn narrow<X: Xlen>(t: &Type<'_>) -> Option<u32> {
    Class::of_xlen::<X>(t).and_then(Class::width).filter(|&w| w > 1)
}

/// 全 XLEN 宽的值 `x` 里 1 的个数
fn popcount<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, x: ValueId) -> ValueId {
    let xlen = e.xlen();
    let rep = |b: u64| -> i64 {
        let mut v = 0u64;
        for i in 0..xlen / 8 {
            v |= b << (8 * i);
        }
        v as i64
    };
    let m1 = e.li(rep(0x55));
    let m2 = e.li(rep(0x33));
    let m4 = e.li(rep(0x0f));
    let ones = e.li(rep(0x01));
    let t = e.srli(x, 1);
    let t = e.and(t, m1);
    let x = e.sub(x, t);
    let a = e.and(x, m2);
    let t = e.srli(x, 2);
    let t = e.and(t, m2);
    let x = e.add(a, t);
    let t = e.srli(x, 4);
    let x = e.add(x, t);
    let x = e.and(x, m4);
    let x = e.mul(x, ones);
    e.srli(x, (xlen - 8) as u8)
}

/// 全 XLEN 宽的值 `x` 的前导 0 个数
pub(super) fn clz<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, mut x: ValueId) -> ValueId {
    let mut s = 1;
    while s < e.xlen() {
        let t = e.srli(x, s as u8);
        x = e.or(x, t);
        s *= 2;
    }
    let n = e.xori(x, -1);
    popcount(e, n)
}

/// 全 XLEN 宽的值 `x` 的末尾 0 个数（0 时为 XLEN）
pub(super) fn ctz<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, x: ValueId) -> ValueId {
    let n = e.neg(x);
    let low = e.and(x, n);
    let m = e.addi(low, -1);
    popcount(e, m)
}

/// `a`（窄，宽 `w`，`w` < XLEN 时已符号扩展）的字节逆序，符号扩展回 XLEN
fn bswap<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, a: ValueId, w: u32) -> ValueId {
    let mask = e.li(0xff);
    let mut out = None;
    for i in 0..w / 8 {
        let b = if i == 0 { a } else { e.srli(a, (8 * i) as u8) };
        let b = e.and(b, mask);
        let sh = w - 8 - 8 * i;
        let b = if sh == 0 { b } else { e.slli(b, sh as u8) };
        out = Some(match out {
            None => b,
            Some(o) => e.or(o, b),
        });
    }
    let r = out.unwrap_or(a);
    if w < e.xlen() { e.sext(r, w) } else { r }
}

/// 全 XLEN 宽的值 `x` 的位逆序：一位、两位、四位一组对调，再逆序字节
fn bitrev<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, mut x: ValueId) -> ValueId {
    let xlen = e.xlen();
    let rep = |b: u64| -> i64 {
        let mut v = 0u64;
        for i in 0..xlen / 8 {
            v |= b << (8 * i);
        }
        v as i64
    };
    for (sh, m) in [(1u8, 0x55u64), (2, 0x33), (4, 0x0f)] {
        let m = e.li(rep(m));
        let a = e.srli(x, sh);
        let a = e.and(a, m);
        let b = e.and(x, m);
        let b = e.slli(b, sh);
        x = e.or(a, b);
    }
    bswap(e, x, xlen)
}

/// 把 `op` 换成单个值 `v`
fn done<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, op: OpId, v: ValueId) -> bool {
    Cast::replace(e.rw, op, &[v]);
    true
}

/// llvm.intr.lifetime.start
struct LifetimeStart;

impl<'a> Rule<'a> for LifetimeStart {
    type Root = llvm::LifetimeStartOp;

    fn rewrite(&self, _: &llvm::LifetimeStartOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        rw.erase(op);
        true
    }
}

/// llvm.intr.lifetime.end
struct LifetimeEnd;

impl<'a> Rule<'a> for LifetimeEnd {
    type Root = llvm::LifetimeEndOp;

    fn rewrite(&self, _: &llvm::LifetimeEndOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        rw.erase(op);
        true
    }
}

/// llvm.freeze：原值（两倍 XLEN 宽的一对）
struct Freeze<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Freeze<X> {
    type Root = llvm::FreezeOp;

    fn rewrite(&self, r: &llvm::FreezeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let pair = wide::<X>(rw.ssa().interners().legacy_type(r.res)).is_some();
        let mut e = Emit::<X>::new(rw, op);
        if pair {
            let Some((lo, hi)) = e.pair(r.val) else { return false };
            e.replace_pair(op, lo, hi);
            return true;
        }
        let Some(v) = e.get(r.val) else { return false };
        done(&mut e, op, v)
    }
}

/// llvm.intr.abs
struct Abs<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Abs<X> {
    type Root = llvm::AbsOp;

    fn rewrite(&self, r: &llvm::AbsOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let xlen = X::BITS;
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        let res_ty = rw.ssa().interners().legacy_type(r.res).clone();
        let mut e = Emit::<X>::new(rw, op);
        if wide::<X>(&res).is_some() {
            let Some((lo, hi)) = e.pair(r.in_) else { return false };
            let s = e.srai(hi, (xlen - 1) as u8);
            let (l, h) = (e.xor(lo, s), e.xor(hi, s));
            let lo2 = e.sub(l, s);
            let borrow = e.sltu(l, s);
            let h = e.sub(h, s);
            let hi2 = e.sub(h, borrow);
            e.replace_pair(op, lo2, hi2);
            return true;
        }
        if narrow::<X>(&res_ty).is_none() {
            return false;
        }
        let Some(a) = e.get(r.in_) else { return false };
        let s = e.srai(a, (xlen - 1) as u8);
        let x = e.xor(a, s);
        let v = e.sub(x, s);
        done(&mut e, op, v)
    }
}

/// llvm.intr.ctpop
struct CtPop<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for CtPop<X> {
    type Root = llvm::CtPopOp;

    fn rewrite(&self, r: &llvm::CtPopOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        let res_ty = rw.ssa().interners().legacy_type(r.res).clone();
        let mut e = Emit::<X>::new(rw, op);
        if wide::<X>(&res).is_some() {
            let Some((lo, hi)) = e.pair(r.in_) else { return false };
            let (a, b) = (popcount(&mut e, lo), popcount(&mut e, hi));
            let v = e.add(a, b);
            let z = e.zero();
            e.replace_pair(op, v, z);
            return true;
        }
        let Some(w) = narrow::<X>(&res_ty) else { return false };
        let Some(a) = e.get(r.in_) else { return false };
        let x = if w < X::BITS { e.zext(a, w) } else { a };
        let v = popcount(&mut e, x);
        done(&mut e, op, v)
    }
}

/// llvm.intr.ctlz
struct Ctlz<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Ctlz<X> {
    type Root = llvm::CountLeadingZerosOp;

    fn rewrite(&self, r: &llvm::CountLeadingZerosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let xlen = X::BITS;
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        let res_ty = rw.ssa().interners().legacy_type(r.res).clone();
        let mut e = Emit::<X>::new(rw, op);
        if wide::<X>(&res).is_some() {
            // 高半不是 0：高半的；否则 XLEN + 低半的
            let Some((lo, hi)) = e.pair(r.in_) else { return false };
            let (a, b) = (clz(&mut e, hi), clz(&mut e, lo));
            let zh = e.seqz(hi);
            let m = e.neg(zh);
            let b = e.and(b, m);
            let v = e.add(a, b);
            let z = e.zero();
            e.replace_pair(op, v, z);
            return true;
        }
        let Some(w) = narrow::<X>(&res_ty) else { return false };
        let Some(a) = e.get(r.in_) else { return false };
        let x = if w < xlen { e.zext(a, w) } else { a };
        let n = clz(&mut e, x);
        let v = if w < xlen { e.addi(n, -i64::from(xlen - w)) } else { n };
        done(&mut e, op, v)
    }
}

/// llvm.intr.cttz
struct Cttz<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Cttz<X> {
    type Root = llvm::CountTrailingZerosOp;

    fn rewrite(&self, r: &llvm::CountTrailingZerosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let xlen = X::BITS;
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        let res_ty = rw.ssa().interners().legacy_type(r.res).clone();
        let mut e = Emit::<X>::new(rw, op);
        if wide::<X>(&res).is_some() {
            // 低半不是 0：低半的；否则 XLEN + 高半的
            let Some((lo, hi)) = e.pair(r.in_) else { return false };
            let (a, b) = (ctz(&mut e, lo), ctz(&mut e, hi));
            let zl = e.seqz(lo);
            let m = e.neg(zl);
            let b = e.and(b, m);
            let v = e.add(a, b);
            let z = e.zero();
            e.replace_pair(op, v, z);
            return true;
        }
        let Some(w) = narrow::<X>(&res_ty) else { return false };
        let Some(a) = e.get(r.in_) else { return false };
        // 窄的：第 w 位放一个 1，0 时得 w
        let x = if w < xlen {
            let one = e.li(1);
            let bit = e.slli(one, w as u8);
            e.or(a, bit)
        } else {
            a
        };
        let v = ctz(&mut e, x);
        done(&mut e, op, v)
    }
}

/// llvm.intr.bswap
struct Bswap<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Bswap<X> {
    type Root = llvm::ByteSwapOp;

    fn rewrite(&self, r: &llvm::ByteSwapOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let xlen = X::BITS;
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        let res_ty = rw.ssa().interners().legacy_type(r.res).clone();
        let mut e = Emit::<X>::new(rw, op);
        if wide::<X>(&res).is_some() {
            let Some((lo, hi)) = e.pair(r.in_) else { return false };
            let (a, b) = (bswap(&mut e, hi, xlen), bswap(&mut e, lo, xlen));
            e.replace_pair(op, a, b);
            return true;
        }
        let Some(w) = narrow::<X>(&res_ty).filter(|w| w % 8 == 0) else { return false };
        let Some(a) = e.get(r.in_) else { return false };
        let v = bswap(&mut e, a, w);
        done(&mut e, op, v)
    }
}

/// llvm.intr.bitreverse：整个 XLEN 逆序后右移掉多出来的位；两倍 XLEN 宽的两半各逆序再对调
struct BitReverse<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for BitReverse<X> {
    type Root = llvm::BitReverseOp;

    fn rewrite(&self, r: &llvm::BitReverseOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let xlen = X::BITS;
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        let res_ty = rw.ssa().interners().legacy_type(r.res).clone();
        let mut e = Emit::<X>::new(rw, op);
        if wide::<X>(&res).is_some() {
            let Some((lo, hi)) = e.pair(r.in_) else { return false };
            let (a, b) = (bitrev(&mut e, hi), bitrev(&mut e, lo));
            e.replace_pair(op, a, b);
            return true;
        }
        let Some(w) = narrow::<X>(&res_ty) else { return false };
        let Some(a) = e.get(r.in_) else { return false };
        let x = bitrev(&mut e, a);
        let v = if w < xlen {
            let t = e.srli(x, (xlen - w) as u8);
            e.sext(t, w)
        } else {
            x
        };
        done(&mut e, op, v)
    }
}

/// llvm.intr.ptrmask：`and`
struct PtrMask<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for PtrMask<X> {
    type Root = llvm::PtrMaskOp;

    fn rewrite(&self, r: &llvm::PtrMaskOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::<X>::new(rw, op);
        let (Some(p), Some(m)) = (e.get(r.ptr), e.get(r.mask)) else { return false };
        let v = e.and(p, m);
        done(&mut e, op, v)
    }
}

/// 漏斗移位：`left` 为 fshl
fn funnel<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, left: bool, a: ValueId, b: ValueId, c: ValueId, res: &Type<'_>) -> bool {
    let xlen = X::BITS;
    if wide::<X>(res).is_some() {
        return super::wide::funnel::<X>(rw, op, left, a, b, c);
    }
    let Some(w) = narrow::<X>(res) else { return false };
    let mut e = Emit::<X>::new(rw, op);
    let (Some(a), Some(b), Some(c)) = (e.get(a), e.get(b), e.get(c)) else { return false };
    let wm = i64::from(w - 1);
    let s = e.andi(c, wm);
    let ns = e.xori(s, -1);
    let ns = e.andi(ns, wm);
    let v = if left {
        // a << s | (b >> 1) >> (w - 1 - s)
        let b = if w < xlen { e.zext(b, w) } else { b };
        let x = e.sll(a, s);
        let y = e.srli(b, 1);
        let y = e.srl(y, ns);
        e.or(x, y)
    } else {
        // (a << 1) << (w - 1 - s) | b >> s
        let b = if w < xlen { e.zext(b, w) } else { b };
        let x = e.slli(a, 1);
        let x = e.sll(x, ns);
        let y = e.srl(b, s);
        e.or(x, y)
    };
    let v = if w < xlen { e.sext(v, w) } else { v };
    done(&mut e, op, v)
}

/// llvm.intr.fshl
struct Fshl<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Fshl<X> {
    type Root = llvm::FshlOp;

    fn rewrite(&self, r: &llvm::FshlOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        funnel::<X>(rw, op, true, r.a, r.b, r.c, &res)
    }
}

/// llvm.intr.fshr
struct Fshr<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Fshr<X> {
    type Root = llvm::FshrOp;

    fn rewrite(&self, r: &llvm::FshrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        funnel::<X>(rw, op, false, r.a, r.b, r.c, &res)
    }
}

/// 结果是不是双精度；不是浮点为 `None`
fn double<X: Xlen>(t: &Type<'_>) -> Option<bool> {
    match Class::of_xlen::<X>(t)? {
        Class::F32 => Some(false),
        Class::F64 => Some(true),
        Class::X(_) | Class::H => None,
    }
}

/// llvm.intr.fabs：`fsgnjx x, x`
struct FAbs<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for FAbs<X> {
    type Root = llvm::FAbsOp;

    fn rewrite(&self, r: &llvm::FAbsOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(d) = double::<X>(rw.ssa().interners().legacy_type(r.res)) else { return false };
        let mut e = Emit::<X>::new(rw, op);
        let Some(x) = e.get(r.in_) else { return false };
        let v = if d { e.v(&riscv::FsgnjxD { rs1: x, rs2: x, ..Default::default() }) } else { e.v(&riscv::FsgnjxS { rs1: x, rs2: x, ..Default::default() }) };
        done(&mut e, op, v)
    }
}

/// llvm.intr.copysign：`fsgnj`
struct CopySign<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for CopySign<X> {
    type Root = llvm::CopySignOp;

    fn rewrite(&self, r: &llvm::CopySignOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(d) = double::<X>(rw.ssa().interners().legacy_type(r.res)) else { return false };
        let mut e = Emit::<X>::new(rw, op);
        let (Some(a), Some(b)) = (e.get(r.a), e.get(r.b)) else { return false };
        let v = if d { e.v(&riscv::FsgnjD { rs1: a, rs2: b, ..Default::default() }) } else { e.v(&riscv::FsgnjS { rs1: a, rs2: b, ..Default::default() }) };
        done(&mut e, op, v)
    }
}

/// llvm.intr.is.fpclass：`fclass` 得一位一类的掩码，与按 LLVM 的类别位（`FPClassTest`）换算的掩码相与、看是不是 0
struct IsFpClass<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for IsFpClass<X> {
    type Root = llvm::IsFPClass;

    fn rewrite(&self, r: &llvm::IsFPClass, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(d) = double::<X>(rw.ssa().value(r.in_).ty()) else { return false };
        if !matches!(r.bit, Attribute::Int { .. }) {
            return false;
        }
        let Some(test) = r.bit.as_i64() else { return false };
        // LLVM 的位：0 sNaN、1 qNaN、2 −∞、3 −正规、4 −次正规、5 −0、6 +0、7 +次正规、8 +正规、9 +∞
        // fclass 的位：0 −∞、1 −正规、2 −次正规、3 −0、4 +0、5 +次正规、6 +正规、7 +∞、8 sNaN、9 qNaN
        const TO_FCLASS: [u32; 10] = [8, 9, 0, 1, 2, 3, 4, 5, 6, 7];
        let mask = TO_FCLASS.iter().enumerate().filter(|&(i, _)| test >> i & 1 == 1).fold(0i64, |m, (_, &b)| m | 1 << b);
        let mut e = Emit::<X>::new(rw, op);
        let Some(x) = e.get(r.in_) else { return false };
        let c = if d { e.v(&riscv::FclassD { rs1: x, ..Default::default() }) } else { e.v(&riscv::FclassS { rs1: x, ..Default::default() }) };
        let v = if mask == 0 {
            e.zero()
        } else {
            let m = e.li(mask);
            let t = e.and(c, m);
            e.snez(t)
        };
        done(&mut e, op, v)
    }
}

/// `a * b + c` 融合成一条 `fmadd`
fn fmadd<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, a: ValueId, b: ValueId, c: ValueId, res: &Type<'_>) -> bool {
    let Some(d) = double::<X>(res) else { return false };
    let mut e = Emit::<X>::new(rw, op);
    let (Some(a), Some(b), Some(c)) = (e.get(a), e.get(b), e.get(c)) else { return false };
    let v = if d { e.v(&riscv::FmaddD { rs1: a, rs2: b, rs3: c, ..Default::default() }) } else { e.v(&riscv::FmaddS { rs1: a, rs2: b, rs3: c, ..Default::default() }) };
    done(&mut e, op, v)
}

/// llvm.intr.fmuladd
struct FMulAdd<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for FMulAdd<X> {
    type Root = llvm::FMulAddOp;

    fn rewrite(&self, r: &llvm::FMulAddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        fmadd::<X>(rw, op, r.a, r.b, r.c, &res)
    }
}

/// llvm.intr.fma
struct Fma<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Fma<X> {
    type Root = llvm::FMAOp;

    fn rewrite(&self, r: &llvm::FMAOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        fmadd::<X>(rw, op, r.a, r.b, r.c, &res)
    }
}

/// 调 C 库的 `name(dst, x, len)`（`len` 为 `None` 时用常量 `fixed`）；结果不要
fn libc<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, cc: RiscvPsabi<X>, name: &str, dst: ValueId, x: ValueId, len: Result<ValueId, &Attribute<'_>>) -> bool {
    let len = {
        let mut e = Emit::<X>::new(rw, op);
        match len {
            Ok(v) if wide::<X>(rw_ty(e.rw, v)).is_some() => match e.pair(v) {
                Some((lo, _)) => lo,
                None => return false,
            },
            Ok(v) => v,
            Err(a @ Attribute::Int { .. }) => match a.as_i64() {
                Some(n) => e.li(n),
                None => return false,
            },
            Err(_) => return false,
        }
    };
    let args: Vec<ValueId> = alloc::vec![dst, x, len];
    if call(rw, op, cc, Ok(String::from(name)), &args, usize::MAX, &[]).is_none() {
        return false;
    }
    rw.erase(op);
    true
}

/// 值 `v` 的类型
fn rw_ty<'r>(rw: &'r Rewriter<'_, '_>, v: ValueId) -> &'r Type<'r> {
    rw.ssa().value(v).ty()
}

/// llvm.intr.memset
struct Memset<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for Memset<X> {
    type Root = llvm::MemsetOp;

    fn rewrite(&self, r: &llvm::MemsetOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        libc(rw, op, self.cc, "memset", r.dst, r.val, Ok(r.len))
    }
}

/// llvm.intr.memset.inline
struct MemsetInline<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for MemsetInline<X> {
    type Root = llvm::MemsetInlineOp;

    fn rewrite(&self, r: &llvm::MemsetInlineOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        libc(rw, op, self.cc, "memset", r.dst, r.val, Err(&r.len))
    }
}

/// llvm.intr.memcpy
struct Memcpy<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for Memcpy<X> {
    type Root = llvm::MemcpyOp;

    fn rewrite(&self, r: &llvm::MemcpyOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        libc(rw, op, self.cc, "memcpy", r.dst, r.src, Ok(r.len))
    }
}

/// llvm.intr.memcpy.inline
struct MemcpyInline<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for MemcpyInline<X> {
    type Root = llvm::MemcpyInlineOp;

    fn rewrite(&self, r: &llvm::MemcpyInlineOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        libc(rw, op, self.cc, "memcpy", r.dst, r.src, Err(&r.len))
    }
}

/// llvm.intr.memmove
struct Memmove<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for Memmove<X> {
    type Root = llvm::MemmoveOp;

    fn rewrite(&self, r: &llvm::MemmoveOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        libc(rw, op, self.cc, "memmove", r.dst, r.src, Ok(r.len))
    }
}

/// `s ^ ((s ^ t) & -m)`：`m`（0 / 1）为 1 时取 `t`，否则取 `s`
fn pick<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, m: ValueId, t: ValueId, s: ValueId) -> ValueId {
    let mask = e.neg(m);
    let d = e.xor(s, t);
    let d = e.and(d, mask);
    e.xor(s, d)
}

/// llvm.intr.sqrt：`fsqrt`
struct Sqrt<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Sqrt<X> {
    type Root = llvm::SqrtOp;

    fn rewrite(&self, r: &llvm::SqrtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(d) = double::<X>(rw.ssa().interners().legacy_type(r.res)) else { return false };
        let mut e = Emit::<X>::new(rw, op);
        let Some(x) = e.get(r.in_) else { return false };
        let v = if d { e.v(&riscv::FsqrtD { rs1: x, ..Default::default() }) } else { e.v(&riscv::FsqrtS { rs1: x, ..Default::default() }) };
        done(&mut e, op, v)
    }
}

/// 饱和加减（`add` 为加，`signed` 为有符号）；`a`、`b` 按值的约定（窄的符号扩展）
fn saturate<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, add: bool, signed: bool, a: ValueId, b: ValueId, w: u32) -> ValueId {
    let xlen = e.xlen();
    let arith = |e: &mut Emit<'_, '_, '_, X>, x, y| if add { e.add(x, y) } else { e.sub(x, y) };
    match (signed, w < xlen) {
        // 算准后夹到 [-2^(w-1), 2^(w-1) - 1]
        (true, true) => {
            let s = arith(e, a, b);
            let hi = e.li((1i64 << (w - 1)) - 1);
            let lo = e.li(-(1i64 << (w - 1)));
            let over = e.slt(hi, s);
            let s = pick(e, over, hi, s);
            let under = e.slt(s, lo);
            pick(e, under, lo, s)
        }
        // 溢出（加：s < a 与 b < 0 不同；减：s < a 与 0 < b 不同）时取 a 的符号对应的极值
        (true, false) => {
            let s = arith(e, a, b);
            let z = e.zero();
            let lt = e.slt(s, a);
            let sb = if add { e.slt(b, z) } else { e.slt(z, b) };
            let over = e.xor(lt, sb);
            let sign = e.srai(a, (xlen - 1) as u8);
            let max = e.li(i64::MAX >> (64 - X::BITS));
            let sat = e.xor(sign, max);
            pick(e, over, sat, s)
        }
        // 零扩展后算：加超过 2^w - 1 时铺满，减有借位时清零，再按约定符号扩展
        (false, narrow) => {
            let (x, y) = if narrow { (e.zext(a, w), e.zext(b, w)) } else { (a, b) };
            let s = arith(e, x, y);
            let r = if add {
                let c = if narrow {
                    let max = e.li((1i64 << w) - 1);
                    e.sltu(max, s)
                } else {
                    e.sltu(s, x)
                };
                let m = e.neg(c);
                e.or(s, m)
            } else {
                let borrow = e.sltu(x, y);
                let m = e.addi(borrow, -1);
                e.and(s, m)
            };
            if narrow { e.sext(r, w) } else { r }
        }
    }
}

/// 饱和加减四条规则共用：不超过 XLEN 的才做
fn sat_rule<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, add: bool, signed: bool, a: ValueId, b: ValueId, res: &Type<'_>) -> bool {
    let Some(w) = narrow::<X>(res) else { return false };
    let mut e = Emit::<X>::new(rw, op);
    let (Some(a), Some(b)) = (e.get(a), e.get(b)) else { return false };
    let v = saturate(&mut e, add, signed, a, b, w);
    done(&mut e, op, v)
}

/// llvm.intr.sadd.sat
struct SAddSat<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for SAddSat<X> {
    type Root = llvm::SAddSat;

    fn rewrite(&self, r: &llvm::SAddSat, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        sat_rule::<X>(rw, op, true, true, r.a, r.b, &res)
    }
}

/// llvm.intr.ssub.sat
struct SSubSat<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for SSubSat<X> {
    type Root = llvm::SSubSat;

    fn rewrite(&self, r: &llvm::SSubSat, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        sat_rule::<X>(rw, op, false, true, r.a, r.b, &res)
    }
}

/// llvm.intr.uadd.sat
struct UAddSat<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for UAddSat<X> {
    type Root = llvm::UAddSat;

    fn rewrite(&self, r: &llvm::UAddSat, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        sat_rule::<X>(rw, op, true, false, r.a, r.b, &res)
    }
}

/// llvm.intr.usub.sat
struct USubSat<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for USubSat<X> {
    type Root = llvm::USubSat;

    fn rewrite(&self, r: &llvm::USubSat, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().interners().legacy_type(r.res).clone();
        sat_rule::<X>(rw, op, false, false, r.a, r.b, &res)
    }
}

/// 登记本文件的规则
pub(super) fn register<X: RvXlen>(t: &mut RuleTable, cc: RiscvPsabi<X>) {
    t.add(Memset { cc }).add(MemsetInline { cc }).add(Memcpy { cc }).add(MemcpyInline { cc }).add(Memmove { cc });
    t.add(LifetimeStart).add(LifetimeEnd).add(Freeze::<X> { _x: core::marker::PhantomData }).add(Abs::<X> { _x: core::marker::PhantomData }).add(CtPop::<X> { _x: core::marker::PhantomData }).add(Ctlz::<X> { _x: core::marker::PhantomData }).add(Cttz::<X> { _x: core::marker::PhantomData }).add(Bswap::<X> { _x: core::marker::PhantomData }).add(BitReverse::<X> { _x: core::marker::PhantomData }).add(PtrMask::<X> { _x: core::marker::PhantomData });
    t.add(Fshl::<X> { _x: core::marker::PhantomData }).add(Fshr::<X> { _x: core::marker::PhantomData }).add(FAbs::<X> { _x: core::marker::PhantomData }).add(CopySign::<X> { _x: core::marker::PhantomData }).add(FMulAdd::<X> { _x: core::marker::PhantomData }).add(Fma::<X> { _x: core::marker::PhantomData }).add(IsFpClass::<X> { _x: core::marker::PhantomData });
    t.add(Sqrt::<X> { _x: core::marker::PhantomData });
    t.add(SAddSat::<X> { _x: core::marker::PhantomData }).add(SSubSat::<X> { _x: core::marker::PhantomData }).add(UAddSat::<X> { _x: core::marker::PhantomData }).add(USubSat::<X> { _x: core::marker::PhantomData });
}
