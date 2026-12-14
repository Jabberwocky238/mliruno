//! 浮点的选指令规则（SSE2 标量）：四则运算、取负、比较、选择、与整数的转换、精度转换、位转换、常量。不是 pass。
//!
//! - `f32` / `f64` 都在 xmm 里，指令按类挑 `ss` / `sd`。两地址：结果与第一个源同一寄存器（寄存器分配按 `tied` 处理）。
//! - `fcmp` 用 `ucomiss` / `ucomisd`：无序时 ZF = PF = CF = 1。条件码同 LLVM：`ogt` a、`oge` ae、`olt` / `ole` 对调后 a / ae、
//!   `one` ne、`ueq` e、`ult` b、`ule` be、`ugt` / `uge` 对调后 b / be、`ord` np、`uno` p；`oeq` 为 e 且 np、`une` 为 ne 或 p（两个条件）。
//! - 取负：与符号位异或；常量：位放进通用寄存器再 `movq` / `movd`。
//! - 整数转浮点 `cvtsi2s?`（64 位源），浮点转整数 `cvtts?2si`（向零舍入，64 位结果）；无符号 `i64` 的两个方向照 LLVM 拆成有符号的转换再修正。
//!   `cvtsi2s?` 只写低位、要读目标的旧值，旧值取一个清零的 xmm。
//! - 选择：条件取负成全 0 / 全 1 的掩码，`(t & m) | (f & ~m)`。

use mlircontext::{Attribute, OpId, ValueId};
use mlirformat::dialects::llvm::{self, FCmpPredicate};
use mlirformat::dialects::x86::{self, Gpr, Size};

use super::super::isel::Isel as _;
use super::super::Cast;
use super::emit::{CC_A, CC_AE, CC_B, CC_BE, CC_E, CC_NE, CC_NP, CC_P, Class, Emit, VV, XV};
use crate::{Rewriter, Rule, RuleTable};

/// 浮点二元运算
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FBin {
    Add,
    Sub,
    Mul,
    Div,
}

fn fbinary(rw: &mut Rewriter<'_, '_>, op: OpId, k: FBin, lhs: ValueId, rhs: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let Some(c) = Class::of(res).filter(|c| c.is_float()) else { return false };
    let mut e = Emit::new(rw, op);
    let (Some(src1), Some(src2)) = (e.get(lhs), e.get(rhs)) else { return false };
    let dst = VV;
    let v = match (k, c) {
        (FBin::Add, Class::F32) => e.v(&x86::AddssRr { src1, src2, dst, ..Default::default() }),
        (FBin::Add, _) => e.v(&x86::AddsdRr { src1, src2, dst, ..Default::default() }),
        (FBin::Sub, Class::F32) => e.v(&x86::SubssRr { src1, src2, dst, ..Default::default() }),
        (FBin::Sub, _) => e.v(&x86::SubsdRr { src1, src2, dst, ..Default::default() }),
        (FBin::Mul, Class::F32) => e.v(&x86::MulssRr { src1, src2, dst, ..Default::default() }),
        (FBin::Mul, _) => e.v(&x86::MulsdRr { src1, src2, dst, ..Default::default() }),
        (FBin::Div, Class::F32) => e.v(&x86::DivssRr { src1, src2, dst, ..Default::default() }),
        (FBin::Div, _) => e.v(&x86::DivsdRr { src1, src2, dst, ..Default::default() }),
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// llvm.fadd
struct FAdd;

impl<'a> Rule<'a> for FAdd {
    type Root = llvm::FAddOp;

    fn rewrite(&self, r: &llvm::FAddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fbinary(rw, op, FBin::Add, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.fsub
struct FSub;

impl<'a> Rule<'a> for FSub {
    type Root = llvm::FSubOp;

    fn rewrite(&self, r: &llvm::FSubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fbinary(rw, op, FBin::Sub, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.fmul
struct FMul;

impl<'a> Rule<'a> for FMul {
    type Root = llvm::FMulOp;

    fn rewrite(&self, r: &llvm::FMulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fbinary(rw, op, FBin::Mul, r.lhs, r.rhs, &r.res)
    }
}

/// llvm.fdiv
struct FDiv;

impl<'a> Rule<'a> for FDiv {
    type Root = llvm::FDivOp;

    fn rewrite(&self, r: &llvm::FDivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fbinary(rw, op, FBin::Div, r.lhs, r.rhs, &r.res)
    }
}

/// 位 `bits` 放进 xmm（`f32` 用低 32 位）
pub(super) fn fbits(e: &mut Emit<'_, '_, '_>, c: Class, bits: i64) -> ValueId {
    let x = e.li(bits);
    if c == Class::F32 { e.v(&x86::MovdRg { src1: x, dst: VV, ..Default::default() }) } else { e.v(&x86::MovqRg { src1: x, dst: VV, ..Default::default() }) }
}

/// llvm.fneg：与符号位异或
struct FNeg;

impl<'a> Rule<'a> for FNeg {
    type Root = llvm::FNegOp;

    fn rewrite(&self, r: &llvm::FNegOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = Class::of(&r.res).filter(|c| c.is_float()) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(a) = e.get(r.operand) else { return false };
        let sign = if c == Class::F32 { 0x8000_0000 } else { i64::MIN };
        let m = fbits(&mut e, c, sign);
        let v = e.v(&x86::XorpsRr { src1: a, src2: m, dst: VV, ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// `fcmp` 之后的条件码：（条件码, 第二个条件码, 是否对调两个操作数）。第二个条件码在 `oeq` 里与第一个相与、在 `une` 里相或；
/// `false` / `true` 为 `None`
pub(super) fn fcmp_cond(p: FCmpPredicate) -> Option<(u8, Option<u8>, bool)> {
    Some(match p {
        FCmpPredicate::Oeq => (CC_E, Some(CC_NP), false),
        FCmpPredicate::Ogt => (CC_A, None, false),
        FCmpPredicate::Oge => (CC_AE, None, false),
        FCmpPredicate::Olt => (CC_A, None, true),
        FCmpPredicate::Ole => (CC_AE, None, true),
        FCmpPredicate::One => (CC_NE, None, false),
        FCmpPredicate::Ord => (CC_NP, None, false),
        FCmpPredicate::Uno => (CC_P, None, false),
        FCmpPredicate::Ueq => (CC_E, None, false),
        FCmpPredicate::Ugt => (CC_B, None, true),
        FCmpPredicate::Uge => (CC_BE, None, true),
        FCmpPredicate::Ult => (CC_B, None, false),
        FCmpPredicate::Ule => (CC_BE, None, false),
        FCmpPredicate::Une => (CC_NE, Some(CC_P), false),
        FCmpPredicate::False | FCmpPredicate::True => return None,
    })
}

/// `ucomis? a, b`（`swap` 时 `b, a`），返回标志
pub(super) fn fcmp(e: &mut Emit<'_, '_, '_>, c: &llvm::FCmpOp, swap: bool) -> Option<ValueId> {
    let class = Class::of(e.rw.ssa().value(c.lhs).ty()).filter(|c| c.is_float())?;
    let (a, b) = (e.get(c.lhs)?, e.get(c.rhs)?);
    let (src1, src2) = if swap { (b, a) } else { (a, b) };
    Some(if class == Class::F32 { e.v(&x86::UcomissRr { src1, src2, ..Default::default() }) } else { e.v(&x86::UcomisdRr { src1, src2, ..Default::default() }) })
}

/// llvm.fcmp：只被同一块里的 `cond_br` 用一次（且只要一个条件）时留给 `cond_br`
struct FCmp;

impl<'a> Rule<'a> for FCmp {
    type Root = llvm::FCmpOp;

    fn rewrite(&self, r: &llvm::FCmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let cond = fcmp_cond(r.predicate);
        if matches!(cond, Some((_, None, _))) && super::super::isel::fused_into_branch(rw, op).is_some() {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let v = match cond {
            None => e.li(i64::from(r.predicate == FCmpPredicate::True)),
            Some((c1, c2, swap)) => {
                let Some(flags) = fcmp(&mut e, r, swap) else { return false };
                let x = e.setcc(flags, c1);
                match c2 {
                    None => x,
                    Some(c2) => {
                        let y = e.setcc(flags, c2);
                        if r.predicate == FCmpPredicate::Oeq { e.and(x, y) } else { e.or(x, y) }
                    }
                }
            }
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// llvm.select（浮点）：`(t & m) | (f & ~m)`，`m` 为条件取负（全 0 / 全 1）
struct FSelect;

impl<'a> Rule<'a> for FSelect {
    type Root = llvm::SelectOp;

    fn rewrite(&self, r: &llvm::SelectOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !Class::of(&r.res).is_some_and(Class::is_float) {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let (Some(c), Some(t), Some(f)) = (e.get(r.condition), e.get(r.true_value), e.get(r.false_value)) else { return false };
        let m = e.neg(c);
        let m = e.v(&x86::MovqRg { src1: m, dst: VV, ..Default::default() });
        let a = e.v(&x86::AndpsRr { src1: t, src2: m, dst: VV, ..Default::default() });
        let b = e.v(&x86::AndnpsRr { src1: m, src2: f, dst: VV, ..Default::default() });
        let v = e.v(&x86::OrpsRr { src1: a, src2: b, dst: VV, ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 清零的 xmm
fn fzero(e: &mut Emit<'_, '_, '_>) -> ValueId {
    let z = e.li(0);
    e.v(&x86::MovqRg { src1: z, dst: VV, ..Default::default() })
}

/// `cvtsi2s?`（64 位有符号源）
fn cvt_from(e: &mut Emit<'_, '_, '_>, c: Class, src2: ValueId) -> ValueId {
    let src1 = fzero(e);
    if c == Class::F32 { e.v(&x86::Cvtsi2ssRr { src1, src2, dst: VV, ..Default::default() }) } else { e.v(&x86::Cvtsi2sdRr { src1, src2, dst: VV, ..Default::default() }) }
}

/// 无符号 64 位转浮点（同 LLVM）：最高位为 0 时直接转；为 1 时转 `(x >> 1) | (x & 1)` 再翻倍（低位并进去保证舍入正确）。
/// 两个都算，按 `x` 的符号用掩码选
fn u64_to_fp(e: &mut Emit<'_, '_, '_>, c: Class, x: ValueId) -> ValueId {
    let a = cvt_from(e, c, x);
    let h = e.lshr(x, 1);
    let l = e.and_imm(x, 1);
    let h = e.or(h, l);
    let b = cvt_from(e, c, h);
    let b = if c == Class::F32 { e.v(&x86::AddssRr { src1: b, src2: b, dst: VV, ..Default::default() }) } else { e.v(&x86::AddsdRr { src1: b, src2: b, dst: VV, ..Default::default() }) };
    let m = e.ashr(x, 63);
    let m = e.v(&x86::MovqRg { src1: m, dst: VV, ..Default::default() });
    let b = e.v(&x86::AndpsRr { src1: b, src2: m, dst: VV, ..Default::default() });
    let a = e.v(&x86::AndnpsRr { src1: m, src2: a, dst: VV, ..Default::default() });
    e.v(&x86::OrpsRr { src1: a, src2: b, dst: VV, ..Default::default() })
}

/// 整数转浮点：`signed` 为 `sitofp`（64 位源：值已按约定扩展）
fn int_to_fp(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let Some(w) = Class::of(rw.ssa().value(arg).ty()).and_then(Class::width) else { return false };
    let Some(c) = Class::of(res).filter(|c| c.is_float()) else { return false };
    let mut e = Emit::new(rw, op);
    let Some(a) = e.get(arg) else { return false };
    if !signed && w == 64 {
        let v = u64_to_fp(&mut e, c, a);
        Cast::replace(e.rw, op, &[v]);
        return true;
    }
    let src2 = match (w, signed) {
        // i1 为 0 / 1：有符号时 1 即 -1
        (1, true) => e.neg(a),
        (1, false) | (_, true) => a,
        (_, false) => e.zext(a, w),
    };
    let src1 = fzero(&mut e);
    let v = if c == Class::F32 {
        e.v(&x86::Cvtsi2ssRr { src1, src2, dst: VV, ..Default::default() })
    } else {
        e.v(&x86::Cvtsi2sdRr { src1, src2, dst: VV, ..Default::default() })
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// llvm.sitofp
struct SIToFP;

impl<'a> Rule<'a> for SIToFP {
    type Root = llvm::SIToFPOp;

    fn rewrite(&self, r: &llvm::SIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp(rw, op, true, r.arg, &r.res)
    }
}

/// llvm.uitofp
struct UIToFP;

impl<'a> Rule<'a> for UIToFP {
    type Root = llvm::UIToFPOp;

    fn rewrite(&self, r: &llvm::UIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp(rw, op, false, r.arg, &r.res)
    }
}

/// 浮点转整数（向零舍入，64 位结果）：`signed` 为 `fptosi`（无符号 `i64` 不做）
fn fp_to_int(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let Some(w) = Class::of(res).and_then(Class::width) else { return false };
    let Some(c) = Class::of(rw.ssa().value(arg).ty()).filter(|c| c.is_float()) else { return false };
    let mut e = Emit::new(rw, op);
    let Some(src1) = e.get(arg) else { return false };
    let cvt = |e: &mut Emit<'_, '_, '_>, src1| if c == Class::F32 { e.v(&x86::Cvttss2siRr { src1, dst: XV, ..Default::default() }) } else { e.v(&x86::Cvttsd2siRr { src1, dst: XV, ..Default::default() }) };
    let v = cvt(&mut e, src1);
    if !signed && w == 64 {
        // ≥ 2^63 的：减去 2^63 再转，补回最高位（同 LLVM）；比较紧挨着 `cmov`（异或改标志）
        let k = fbits(&mut e, c, if c == Class::F32 { 0x5f00_0000 } else { 0x43e0_0000_0000_0000 });
        let t = if c == Class::F32 { e.v(&x86::SubssRr { src1, src2: k, dst: VV, ..Default::default() }) } else { e.v(&x86::SubsdRr { src1, src2: k, dst: VV, ..Default::default() }) };
        let big = cvt(&mut e, t);
        let top = e.li(i64::MIN);
        let big = e.xor(big, top);
        let f = if c == Class::F32 { e.v(&x86::UcomissRr { src1, src2: k, ..Default::default() }) } else { e.v(&x86::UcomisdRr { src1, src2: k, ..Default::default() }) };
        let v = e.select(f, super::emit::CC_AE, big, v);
        Cast::replace(e.rw, op, &[v]);
        return true;
    }
    let v = match w {
        1 => e.and_imm(v, 1),
        2..64 => e.sext(v, w),
        _ => v,
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// llvm.fptosi
struct FPToSI;

impl<'a> Rule<'a> for FPToSI {
    type Root = llvm::FPToSIOp;

    fn rewrite(&self, r: &llvm::FPToSIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int(rw, op, true, r.arg, &r.res)
    }
}

/// llvm.fptoui
struct FPToUI;

impl<'a> Rule<'a> for FPToUI {
    type Root = llvm::FPToUIOp;

    fn rewrite(&self, r: &llvm::FPToUIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int(rw, op, false, r.arg, &r.res)
    }
}

/// 精度转换：`cvtss2sd` / `cvtsd2ss`（目标的旧值取源本身）
fn fp_convert(rw: &mut Rewriter<'_, '_>, op: OpId, arg: ValueId, res: &mlircontext::Type<'_>) -> bool {
    let (Some(from), Some(to)) = (Class::of(rw.ssa().value(arg).ty()), Class::of(res)) else { return false };
    let mut e = Emit::new(rw, op);
    let Some(a) = e.get(arg) else { return false };
    let v = match (from, to) {
        (Class::F32, Class::F64) => e.v(&x86::Cvtss2sdRr { src1: a, src2: a, dst: VV, ..Default::default() }),
        (Class::F64, Class::F32) => e.v(&x86::Cvtsd2ssRr { src1: a, src2: a, dst: VV, ..Default::default() }),
        _ => return false,
    };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// llvm.fpext
struct FPExt;

impl<'a> Rule<'a> for FPExt {
    type Root = llvm::FPExtOp;

    fn rewrite(&self, r: &llvm::FPExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_convert(rw, op, r.arg, &r.res)
    }
}

/// llvm.fptrunc
struct FPTrunc;

impl<'a> Rule<'a> for FPTrunc {
    type Root = llvm::FPTruncOp;

    fn rewrite(&self, r: &llvm::FPTruncOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_convert(rw, op, r.arg, &r.res)
    }
}

/// llvm.bitcast：同类寄存器不用指令；整数 ⇄ 浮点用 `movq` / `movd`（32 位整数取出后补符号扩展）
struct Bitcast;

impl<'a> Rule<'a> for Bitcast {
    type Root = llvm::BitcastOp;

    fn rewrite(&self, r: &llvm::BitcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (Some(from), Some(to)) = (Class::of(rw.ssa().value(r.arg).ty()), Class::of(&r.res)) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(a) = e.get(r.arg) else { return false };
        let v = match (from, to) {
            (Class::X(x), Class::X(y)) if x == y => a,
            (Class::F32, Class::F32) | (Class::F64, Class::F64) => a,
            (Class::X(32), Class::F32) => e.v(&x86::MovdRg { src1: a, dst: VV, ..Default::default() }),
            (Class::X(64), Class::F64) => e.v(&x86::MovqRg { src1: a, dst: VV, ..Default::default() }),
            (Class::F32, Class::X(32)) => {
                let w = e.v(&x86::MovdGr { src1: a, dst: Gpr { size: Size::D, num: None }, ..Default::default() });
                e.sext(w, 32)
            }
            (Class::F64, Class::X(64)) => e.v(&x86::MovqGr { src1: a, dst: XV, ..Default::default() }),
            _ => return false,
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 浮点常量的原文换成位（`1.5`、`-0.0`、`0x7FC00000`）
fn float_bits(lit: &str, double: bool) -> Option<i64> {
    let lit = lit.trim();
    if let Some(h) = lit.strip_prefix("0x").or_else(|| lit.strip_prefix("0X")) {
        return Some(u64::from_str_radix(h, 16).ok()? as i64);
    }
    let x: f64 = lit.parse().ok()?;
    Some(if double { x.to_bits() as i64 } else { i64::from((x as f32).to_bits()) })
}

/// llvm.mlir.constant（浮点）：位放进通用寄存器再 `movq` / `movd`
struct FConstant;

impl<'a> Rule<'a> for FConstant {
    type Root = llvm::ConstantOp;

    fn rewrite(&self, r: &llvm::ConstantOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = Class::of(&r.res).filter(|c| c.is_float()) else { return false };
        // 浮点类型的整数字面量（`0x7FF0000000000000 : f64`）是位型
        let (Attribute::Float { lit, .. } | Attribute::Int { lit, .. }) = &r.value else { return false };
        let Some(bits) = float_bits(lit, c == Class::F64) else { return false };
        let mut e = Emit::new(rw, op);
        let v = fbits(&mut e, c, bits);
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 登记本文件的规则
pub(super) fn register(t: &mut RuleTable) {
    t.add(FAdd).add(FSub).add(FMul).add(FDiv).add(FNeg).add(FCmp).add(FSelect);
    t.add(SIToFP).add(UIToFP).add(FPToSI).add(FPToUI).add(FPExt).add(FPTrunc).add(Bitcast).add(FConstant);
}
