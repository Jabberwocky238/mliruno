//! aarch64 自己的 llvm 内建函数选指令规则；与目标无关的（`memcpy`、`ctlz`、`bswap`、最值、饱和加减……）在
//! `conversions/isel/intr.rs`。
//!
//! - `fabs`：`fabs`；`maxnum` / `minnum`：`fmaxnm` / `fminnm`。
//! - `llvm.aarch64.neon.pmull64(i64, i64)`：两个源各 `fmov d, x` 后 `pmull`；结果是 `vector<16xi8>`（同 LLVM）就是那个 q 寄存器，
//!   是 `i128` 时低半 `fmov x, d`、高半 `ext #8` 后 `fmov x, d`，放一对 `x`。
//! - `llvm.aarch64.neon.{sqdmulh,umaxp,tbl1}.<向量类型>(a, b)`：一条 `sqdmulh` / `umaxp` / `tbl`（排列取结果类型；64 位向量
//!   放在寄存器低半，用 `.4h` / `.2s` / `.8b` 排列）。

use crate::behaviors::ISelExp;
use mlircontext::{OpId, ValueId};
use mlirformat::dialects::aarch64::{self, FloatReg, FpSize, Fpr};
use mlirformat::dialects::llvm;

use crate::behaviors::ISel;
use crate::passes::conversions::Cast;
use super::emit::{Class, Emit, XV};
use crate::{Rewriter, Rule, RuleTable};

/// 浮点类的大小；不是 f32 / f64 时为 `None`
fn fp(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<FloatReg> {
    Class::of(rw.ssa().value(v).ty()).and_then(Class::fp).map(|size| FloatReg { size, num: None })
}

struct FAbs {
    x: ISelExp,
}

impl<'a> Rule<'a> for FAbs {
    type Root = llvm::FAbsOp;

    fn rewrite(&self, r: &llvm::FAbsOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(rd) = fp(rw, r.in_) else { return false };
        let mut e = Emit::new(rw, op, self.x);
        let Some(x) = e.get(r.in_) else { return false };
        let v = e.v(&aarch64::Fabs { rn: x, rd, ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// FABSBITS 的 `and` / `xor`：只给一个浮点 bitcast 用、另一边是常量时放第 1 轮转换——外面的 bitcast 先在第 0 轮认出整条
/// （规则按 op 先后转，`and` 在前会先被换成 aarch64 的 `and`，bitcast 就认不出了）
pub(super) fn sign_mask_for_float(ssa: &mlirformat::SsaCfg<'_>, o: OpId) -> bool {
    use crate::consts::ConstQuery as _;
    let op = ssa.op(o);
    // 里层的 `bitcast x` 也放第 1 轮：它在前、先转换的话 `and` 的操作数就成了类型转换，外层 bitcast 也认不出
    if op.is::<llvm::BitcastOp>() {
        let Some(&res) = op.results().first() else { return false };
        return ssa.value(res).uses().iter().any(|u| !ssa.op(u.op).is::<llvm::BitcastOp>() && sign_mask_for_float(ssa, u.op));
    }
    let (l, r) = if let Some(a) = op.get::<llvm::AndOp>() {
        (a.lhs, a.rhs)
    } else if let Some(x) = op.get::<llvm::XOrOp>() {
        (x.lhs, x.rhs)
    } else {
        return false;
    };
    let Some(&res) = op.results().first() else { return false };
    let [u] = ssa.value(res).uses() else { return false };
    ssa.op(u.op).is::<llvm::BitcastOp>() && (ssa.const_int(l).is_some() || ssa.const_int(r).is_some())
}

/// （原试验开关 MLIRUNO_EXP_FABSBITS 转默认）浮点数按位清 / 翻符号位：`bitcast (and (bitcast x), 0x7fff…)` → `fabs`，
/// `bitcast (xor (bitcast x), 0x8000…)` → `fneg`（同 LLVM instcombine；libm atan 的 `f64::from_bits(x.to_bits() & (u64::MAX / 2))`，
/// 原来 `fmov x, d; and; fmov d, x` 三条）。中间的整数值只给这里用时才换
struct FAbsBits {
    x: ISelExp,
}

impl<'a> Rule<'a> for FAbsBits {
    type Root = llvm::BitcastOp;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::BitcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(size) = Class::of(rw.ssa().interners().legacy_type(r.res)).and_then(Class::fp) else { return false };
        let bits: u32 = match size {
            FpSize::S => 32,
            FpSize::D => 64,
            _ => return false,
        };
        use crate::consts::ConstQuery as _;
        let ssa = rw.ssa();
        let v = ssa.value(r.arg);
        if v.uses().len() != 1 {
            return false;
        }
        let konst = |x: ValueId| ssa.const_int(x).and_then(mlircontext::ApInt::as_u64).map(|k| k & if bits == 64 { u64::MAX } else { 0xffff_ffff });
        let sign = 1u64 << (bits - 1);
        // （整数的两个操作数，是 fabs 还是 fneg）
        let (pair, abs) = if let Some(a) = v.defining::<llvm::AndOp>() {
            ((a.lhs, a.rhs), true)
        } else if let Some(x) = v.defining::<llvm::XOrOp>() {
            ((x.lhs, x.rhs), false)
        } else {
            return false;
        };
        let want = if abs { sign - 1 } else { sign };
        let src = if konst(pair.1) == Some(want) {
            pair.0
        } else if konst(pair.0) == Some(want) {
            pair.1
        } else {
            return false;
        };
        // 源是同宽浮点数的 bitcast
        let Some(b) = ssa.value(src).defining::<llvm::BitcastOp>() else { return false };
        if Class::of(ssa.value(b.arg).ty()).and_then(Class::fp) != Some(size) {
            return false;
        }
        let x0 = b.arg;
        let mut e = Emit::new(rw, op, self.x);
        let Some(x) = e.get(x0) else { return false };
        let rd = FloatReg { size, num: None };
        let out = if abs { e.v(&aarch64::Fabs { rn: x, rd, ..Default::default() }) } else { e.v(&aarch64::Fneg { rn: x, rd, ..Default::default() }) };
        Cast::replace(e.rw, op, &[out]);
        true
    }
}

struct MaxNum {
    x: ISelExp,
}

impl<'a> Rule<'a> for MaxNum {
    type Root = llvm::MaxNumOp;

    fn rewrite(&self, r: &llvm::MaxNumOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(rd) = fp(rw, r.a) else { return false };
        let mut e = Emit::new(rw, op, self.x);
        let (Some(x), Some(y)) = (e.get(r.a), e.get(r.b)) else { return false };
        let v = e.v(&aarch64::Fmaxnm { rn: x, rm: y, rd, ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

struct MinNum {
    x: ISelExp,
}

impl<'a> Rule<'a> for MinNum {
    type Root = llvm::MinNumOp;

    fn rewrite(&self, r: &llvm::MinNumOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(rd) = fp(rw, r.a) else { return false };
        let mut e = Emit::new(rw, op, self.x);
        let (Some(x), Some(y)) = (e.get(r.a), e.get(r.b)) else { return false };
        let v = e.v(&aarch64::Fminnm { rn: x, rm: y, rd, ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

struct Pmull64 {
    x: ISelExp,
}

impl<'a> Rule<'a> for Pmull64 {
    type Root = llvm::CallIntrinsicOp;

    fn rewrite(&self, r: &llvm::CallIntrinsicOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !matches!(&r.intrin, mlircontext::Attribute::Str { lit, .. } if &**lit == "llvm.aarch64.neon.pmull64") || r.args.len() != 2 {
            return false;
        }
        let d = Fpr { size: FpSize::D, num: None };
        let mut e = Emit::new(rw, op, self.x);
        let (Some(a), Some(b)) = (e.get(r.args[0]), e.get(r.args[1])) else { return false };
        let a = e.v(&aarch64::FmovToFp { rn: a, rd: d, wide: true });
        let b = e.v(&aarch64::FmovToFp { rn: b, rd: d, wide: true });
        let p = e.v(&aarch64::Pmull { rn: a, rm: b, rd: aarch64::V1q::default(), ..Default::default() });
        // LLVM 的签名是 `<16 x i8>`（向量放一个 q 寄存器）；`i128` 的放一对 x
        if !r.results.first().is_some_and(|&t| super::emit::is_wide(e.rw.ssa().interners().legacy_type(t))) {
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

/// `llvm.call_intrinsic "llvm.aarch64.fjcvtzs"(f64) -> i32`；`"llvm.aarch64.neon.uaddlv.i32.v{8,16}i8"(向量) -> i32`
struct Unary {
    x: ISelExp,
}

impl<'a> Rule<'a> for Unary {
    type Root = llvm::CallIntrinsicOp;

    fn rewrite(&self, r: &llvm::CallIntrinsicOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mlircontext::Attribute::Str { lit, .. } = &r.intrin else { return false };
        let &[a] = r.args.as_slice() else { return false };
        let name = alloc::string::String::from(&**lit);
        let mut e = Emit::new(rw, op, self.x);
        let rd = aarch64::Gpr { wide: false, num: None };
        let v = match name.as_str() {
            "llvm.aarch64.fjcvtzs" => {
                let Some(rn) = e.get(a) else { return false };
                e.v(&aarch64::Fjcvtzs { rn, ..Default::default() })
            }
            "llvm.aarch64.neon.uaddlv.i32.v16i8" | "llvm.aarch64.neon.uaddlv.i32.v8i8" => {
                let Some(rn) = e.get(a) else { return false };
                let s = e.v(&aarch64::UaddlvB { rn, rd: aarch64::FprH { num: None }, ..Default::default() });
                e.v(&aarch64::FmovToGp { rn: s, rd, from: FpSize::S })
            }
            _ => return false,
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// `llvm.call_intrinsic "llvm.aarch64.crc32{,c}{b,h,w,x}"(crc: i32, 数据) -> i32`：一条 `crc32*`，虚拟寄存器（同 LLVM）。
/// 结果写 W（高 32 位为 0），按约定补符号扩展；只被只看低位的使用者用到（下一次 `crc32*` 的 crc 等）时不补
struct Crc32 {
    x: ISelExp,
}

impl<'a> Rule<'a> for Crc32 {
    type Root = llvm::CallIntrinsicOp;

    fn rewrite(&self, r: &llvm::CallIntrinsicOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mlircontext::Attribute::Str { lit, .. } = &r.intrin else { return false };
        let Some(insn) = lit.strip_prefix("llvm.aarch64.") else { return false };
        if r.args.len() != 2 {
            return false;
        }
        let insn = alloc::string::String::from(insn);
        let rd = aarch64::Gpr { wide: false, num: None };
        let mut e = Emit::new(rw, op, self.x);
        let (Some(rn), Some(rm)) = (e.get(r.args[0]), e.get(r.args[1])) else { return false };
        let v = match insn.as_str() {
            "crc32b" => e.v(&aarch64::Crc32b { rn, rm, rd, ..Default::default() }),
            "crc32h" => e.v(&aarch64::Crc32h { rn, rm, rd, ..Default::default() }),
            "crc32w" => e.v(&aarch64::Crc32w { rn, rm, rd, ..Default::default() }),
            "crc32x" => e.v(&aarch64::Crc32x { rn, rm, rd, ..Default::default() }),
            "crc32cb" => e.v(&aarch64::Crc32cb { rn, rm, rd, ..Default::default() }),
            "crc32ch" => e.v(&aarch64::Crc32ch { rn, rm, rd, ..Default::default() }),
            "crc32cw" => e.v(&aarch64::Crc32cw { rn, rm, rd, ..Default::default() }),
            "crc32cx" => e.v(&aarch64::Crc32cx { rn, rm, rd, ..Default::default() }),
            _ => return false,
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// `llvm.call_intrinsic "llvm.aarch64.neon.<名>.<向量类型>"(a, b)` 直接对到一条向量指令（同 LLVM；rustc 后端的 stdarch
/// 内建按 `link_name` 交下来，不逐道展开）：`sqdmulh`（`h` / `s` 道）、`umaxp`（无 `d` 道）、`tbl1`（表 `16b`，下标与结果
/// `16b` / `8b`）。排列取结果类型：128 位为 `Q`，64 位向量放在寄存器低半
struct NeonBinary {
    x: ISelExp,
}

impl<'a> Rule<'a> for NeonBinary {
    type Root = llvm::CallIntrinsicOp;

    fn rewrite(&self, r: &llvm::CallIntrinsicOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mlircontext::Attribute::Str { lit, .. } = &r.intrin else { return false };
        let Some(rest) = lit.strip_prefix("llvm.aarch64.neon.") else { return false };
        let Some((name, _)) = rest.split_once('.') else { return false };
        let name = alloc::string::String::from(name);
        let (&[a, b], &[res]) = (r.args.as_slice(), r.results.as_slice()) else { return false };
        let res = rw.ssa().interners().legacy_type(res);
        let Some(Class::V { lane, float: false, bits }) = Class::of(&res) else { return false };
        let q = match bits {
            128 => true,
            64 => false,
            _ => return false,
        };
        let Some(size) = aarch64::VSize::from_bits(lane) else { return false };
        let rd = aarch64::VReg { q, size, num: None };
        let ok = match name.as_str() {
            "sqdmulh" => matches!(lane, 16 | 32),
            "umaxp" => lane != 64,
            "tbl1" => lane == 8,
            _ => false,
        };
        if !ok {
            return false;
        }
        let mut e = Emit::new(rw, op, self.x);
        let (Some(rn), Some(rm)) = (e.get(a), e.get(b)) else { return false };
        let v = match name.as_str() {
            "sqdmulh" => e.v(&aarch64::SqdmulhV { rn, rm, rd, ..Default::default() }),
            "umaxp" => e.v(&aarch64::UmaxpV { rn, rm, rd, ..Default::default() }),
            _ => e.v(&aarch64::Tbl1V { rn, rm, rd: aarch64::VBytes { q, num: None }, ..Default::default() }),
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// `ctpop`（2..=64 位）：零扩展后 `cnt` + `addv`（[`Emit::popcount`]）；公共规则用 SWAR 展开
struct CtPop {
    x: ISelExp,
}

impl<'a> Rule<'a> for CtPop {
    type Root = llvm::CtPopOp;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::CtPopOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = <Emit<'_, '_, '_> as ISel<'_, '_>>::width_of(rw.ssa().value(r.in_).ty()).filter(|&w| w > 1) else { return false };
        let mut e = Emit::new(rw, op, self.x);
        let Some(x) = e.get(r.in_) else { return false };
        let v = e.zext(x, w);
        let n = e.popcount(v);
        e.replace(op, &[n]);
        true
    }
}

pub(super) fn register(t: &mut RuleTable, x: ISelExp) {
    t.add(FAbs { x }).add(FAbsBits { x }).add(MaxNum { x }).add(MinNum { x });
    t.add(Pmull64 { x }).add(Crc32 { x }).add(Unary { x }).add(NeonBinary { x });
    t.add(CtPop { x });
}
