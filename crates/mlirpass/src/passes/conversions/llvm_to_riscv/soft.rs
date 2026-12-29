//! 软件浮点：硬件没有的浮点类型（没有 F 时的 `f32`、没有 D 时的 `f64`，见 [`Fpu`]）。不是 pass。同 LLVM 的 softening：
//!
//! - 选指令前（[`retype`]）函数里这些类型的值（op 结果、块参数）一律换成同宽的整数，读写、传参、返回、选择、块参数都走整数的
//!   路子，正合软浮点调用约定（同宽整数的位置）。浮点 op 本身不动，它们的硬件规则见到整数类型不匹配，由这里的规则接手。
//! - 运算调 compiler-rt：`__{add,sub,mul,div}{s,d}f3`、`__extendsfdf2` / `__truncdfsf2`、`__fix{,uns}{s,d}f{s,d}i`、
//!   `__float{,un}{s,d}i{s,d}f`；比较调 `__{eq,ne,lt,le,gt,ge,unord}{s,d}f2` 后与 0 比（无序谓词用对应有序谓词的反面函数，
//!   `ueq` / `one` 另调 `__unord*`）。`frem`、`sqrt`、`maxnum` / `minnum`、`fma` 调 libm 的同名函数；`fmuladd` 不融合（乘、加各调一次）。
//! - 取负、`fabs`、`copysign` 是对符号位的整数运算；同宽的位转换就是原值；浮点常量换成它的位。

use crate::passes::RvXlen;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId};
use StaticSingleAssignment;
use mlirformat::dialects::llvm::{self, FCmpPredicate};

use crate::passes::conversions::{Cast, Split};
use mlirformat::dialects::riscv::{FloatAbi, RiscvPsabi};
use super::ctrl::call;
use super::emit::{Class, Emit, wide};
use crate::{Rewriter, Rule, RuleTable};

/// 硬件的浮点（`-march` 的 F / D）：`Soft` 没有、`Single` 只有 F、`Double` 有 F 与 D。用 [`FloatAbi`] 的三档表示
pub(super) type Fpu = FloatAbi;

/// 浮点类型 `t` 在硬件 `fpu` 下要不要软件做：是的话返回同宽的整数类型
fn soft_type(t: Ty, fpu: Fpu) -> Option<Ty> {
    match (t, fpu) {
        (TypeData::Float(mlircontext::FloatKind::F32), FloatAbi::Soft) => Some(Ty::I32),
        (TypeData::Float(mlircontext::FloatKind::F64), FloatAbi::Soft | FloatAbi::Single) => Some(Ty::I64),
        _ => None,
    }
}

/// 函数 `f` 里软件做的浮点值（op 结果、块参数）换成同宽的整数
pub(super) fn retype(ssa: &mut StaticSingleAssignment<'_>, f: OpId, fpu: Fpu) {
    if fpu == FloatAbi::Double {
        return;
    }
    let mut values = Vec::new();
    for o in Split::ops_within(ssa, f, &[]) {
        values.extend(ssa.op(o).results().iter().copied());
        for &r in ssa.op(o).regions() {
            for &b in ssa.region(r).blocks() {
                values.extend(ssa.block(b).args().iter().copied());
            }
        }
    }
    for &r in ssa.op(f).regions() {
        for &b in ssa.region(r).blocks() {
            values.extend(ssa.block(b).args().iter().copied());
        }
    }
    for v in values {
        if let Some(t) = soft_type(ssa.value(v).ty(), fpu) {
            let h_ty = ssa.cfg().interners().legacy_ty(&t);
            ssa.value_mut(v).set_ty(h_ty);
        }
    }
}

/// 软件做的浮点值（已换成整数）的位宽：32 / 64；不是为 `None`
fn soft_width(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<u32> {
    match rw.ssa().value(v).ty() {
        TypeData::Integer { width: w @ (32 | 64), .. } => Some(*w),
        _ => None,
    }
}

/// 位宽对应的运行库后缀：32 为 `sf`、64 为 `df`
const fn kind(w: u32) -> &'static str {
    if w == 32 { "sf" } else { "df" }
}

/// libm 的名字：单精度加 `f`
fn libm(name: &str, w: u32) -> String {
    if w == 32 { alloc::format!("{name}f") } else { String::from(name) }
}

/// 调 `name`（实参 `args`），结果的类型为 `res`，替换 `op`
fn libcall<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, cc: RiscvPsabi<X>, name: String, args: &[ValueId], res: Ty) -> bool {
    let Some(rets) = Class::parts::<X>(res) else { return false };
    let Some(vals) = call(rw, op, cc, Ok(name), args, usize::MAX, &[rets]) else { return false };
    if vals.len() == 1 {
        Cast::replace(rw, op, &vals);
    } else {
        Cast::replace_many(rw, op, &vals);
    }
    true
}

/// 二元运算：`__<name><sf|df>3`（`frem` 走 libm，`name` 为 `None`）
fn binary<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, cc: RiscvPsabi<X>, name: Option<&str>, lhs: ValueId, rhs: ValueId, res: Ty) -> bool {
    let Some(w) = soft_width(rw, lhs) else { return false };
    let f = match name {
        Some(n) => alloc::format!("__{n}{}3", kind(w)),
        None => libm("fmod", w),
    };
    libcall(rw, op, cc, f, &[lhs, rhs], res)
}

/// llvm.fadd
struct FAdd<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for FAdd<X> {
    type Root = llvm::FAddOp;

    fn rewrite(&self, r: &llvm::FAddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        binary(rw, op, self.cc, Some("add"), r.lhs, r.rhs, &res)
    }
}

/// llvm.fsub
struct FSub<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for FSub<X> {
    type Root = llvm::FSubOp;

    fn rewrite(&self, r: &llvm::FSubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        binary(rw, op, self.cc, Some("sub"), r.lhs, r.rhs, &res)
    }
}

/// llvm.fmul
struct FMul<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for FMul<X> {
    type Root = llvm::FMulOp;

    fn rewrite(&self, r: &llvm::FMulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        binary(rw, op, self.cc, Some("mul"), r.lhs, r.rhs, &res)
    }
}

/// llvm.fdiv
struct FDiv<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for FDiv<X> {
    type Root = llvm::FDivOp;

    fn rewrite(&self, r: &llvm::FDivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        binary(rw, op, self.cc, Some("div"), r.lhs, r.rhs, &res)
    }
}

/// llvm.frem
struct FRem<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for FRem<X> {
    type Root = llvm::FRemOp;

    fn rewrite(&self, r: &llvm::FRemOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        binary(rw, op, self.cc, None, r.lhs, r.rhs, &res)
    }
}

/// 符号位的整数运算：`keep` 为保留的位（其余清零）、`flip` 为异或的位，都只作用在（RV32 `f64` 的高半）最高位所在的那个字上
fn sign_op<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, x: ValueId, f: &dyn Fn(&mut Emit<'_, '_, '_, X>, ValueId, i64) -> ValueId) -> bool {
    let Some(w) = soft_width(rw, x) else { return false };
    let mut e = Emit::<X>::new(rw, op);
    // 符号位的掩码（RV64 的 `i32` 按约定符号扩展：掩码也符号扩展）
    let sign = if w.min(X::BITS) == 32 { i64::from(i32::MIN) } else { i64::MIN };
    if wide::<X>(e.rw.ssa().value(x).ty()).is_some() {
        let Some((lo, hi)) = e.pair(x) else { return false };
        let hi = f(&mut e, hi, sign);
        e.replace_pair(op, lo, hi);
        return true;
    }
    let Some(a) = e.get(x) else { return false };
    let v = f(&mut e, a, sign);
    Cast::replace(e.rw, op, &[v]);
    true
}

/// llvm.fneg：翻符号位
struct FNeg<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for FNeg<X> {
    type Root = llvm::FNegOp;

    fn rewrite(&self, r: &llvm::FNegOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        sign_op::<X>(rw, op, r.operand, &|e, a, sign| {
            let k = e.li(sign);
            e.xor(a, k)
        })
    }
}

/// llvm.intr.fabs：清符号位
struct FAbs<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for FAbs<X> {
    type Root = llvm::FAbsOp;

    fn rewrite(&self, r: &llvm::FAbsOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        sign_op::<X>(rw, op, r.in_, &|e, a, sign| {
            let k = e.li(!sign);
            e.and(a, k)
        })
    }
}

/// llvm.intr.copysign：`a` 的其余位、`b` 的符号位
struct CopySign<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for CopySign<X> {
    type Root = llvm::CopySignOp;

    fn rewrite(&self, r: &llvm::CopySignOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let b = r.b;
        let mut e = Emit::<X>::new(rw, op);
        // `b` 里有符号位的那个字
        let sb = if wide::<X>(e.rw.ssa().value(b).ty()).is_some() { e.pair(b).map(|p| p.1) } else { e.get(b) };
        let Some(sb) = sb else { return false };
        sign_op::<X>(e.rw, op, r.a, &|e, a, sign| {
            let k = e.li(sign);
            let s = e.and(sb, k);
            let nk = e.li(!sign);
            let m = e.and(a, nk);
            e.or(m, s)
        })
    }
}

/// llvm.fcmp：调比较函数，结果与 0 比
struct FCmp<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for FCmp<X> {
    type Root = llvm::FCmpOp;

    fn rewrite(&self, r: &llvm::FCmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = soft_width(rw, r.lhs) else { return false };
        let k = kind(w);
        let cc = self.cc;
        // （函数, 怎么与 0 比）：0 `== 0`、1 `!= 0`、2 `< 0`、3 `<= 0`、4 `> 0`、5 `>= 0`
        let one = |rw: &mut Rewriter<'_, '_>, f: &str, how: u8| -> Option<ValueId> {
            let vals = call(rw, op, cc, Ok(alloc::format!("__{f}{k}2")), &[r.lhs, r.rhs], usize::MAX, &[alloc::vec![Class::X(32)]])?;
            let x = vals[0];
            let mut e = Emit::<X>::new(rw, op);
            let z = e.zero();
            Some(match how {
                0 => e.seqz(x),
                1 => e.snez(x),
                2 => e.slt(x, z),
                3 => {
                    let t = e.slt(z, x);
                    e.xori(t, 1)
                }
                4 => e.slt(z, x),
                _ => {
                    let t = e.slt(x, z);
                    e.xori(t, 1)
                }
            })
        };
        let v = match r.predicate {
            FCmpPredicate::False | FCmpPredicate::True => {
                let mut e = Emit::<X>::new(rw, op);
                Some(if r.predicate == FCmpPredicate::True { e.li(1) } else { e.zero() })
            }
            FCmpPredicate::Oeq => one(rw, "eq", 0),
            FCmpPredicate::Une => one(rw, "ne", 1),
            FCmpPredicate::Olt => one(rw, "lt", 2),
            FCmpPredicate::Ole => one(rw, "le", 3),
            FCmpPredicate::Ogt => one(rw, "gt", 4),
            FCmpPredicate::Oge => one(rw, "ge", 5),
            FCmpPredicate::Uno => one(rw, "unord", 1),
            FCmpPredicate::Ord => one(rw, "unord", 0),
            // 无序或小于：不是"有序且 >="（`__ge*` 无序时回负数）
            FCmpPredicate::Ult => one(rw, "ge", 2),
            FCmpPredicate::Ule => one(rw, "gt", 3),
            FCmpPredicate::Ugt => one(rw, "le", 4),
            FCmpPredicate::Uge => one(rw, "lt", 5),
            FCmpPredicate::Ueq | FCmpPredicate::One => {
                let ueq = r.predicate == FCmpPredicate::Ueq;
                let (Some(a), Some(b)) = (one(rw, "eq", if ueq { 0 } else { 1 }), one(rw, "unord", if ueq { 1 } else { 0 })) else { return false };
                let mut e = Emit::<X>::new(rw, op);
                Some(if ueq { e.or(a, b) } else { e.and(a, b) })
            }
        };
        let Some(v) = v else { return false };
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// llvm.fpext：`__extendsfdf2`
struct FPExt<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for FPExt<X> {
    type Root = llvm::FPExtOp;

    fn rewrite(&self, r: &llvm::FPExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !matches!(rw.ssa().cfg().interners().legacy_type(r.res), TypeData::Integer { width: 64, .. }) {
            return false;
        }
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        libcall(rw, op, self.cc, String::from("__extendsfdf2"), &[r.arg], &res)
    }
}

/// llvm.fptrunc：`__truncdfsf2`
struct FPTrunc<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for FPTrunc<X> {
    type Root = llvm::FPTruncOp;

    fn rewrite(&self, r: &llvm::FPTruncOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if soft_width(rw, r.arg) != Some(64) {
            return false;
        }
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        libcall(rw, op, self.cc, String::from("__truncdfsf2"), &[r.arg], &res)
    }
}

/// 浮点转整数：`__fix{,uns}<sf|df><si|di>`；比 32 位窄的结果按约定扩展
fn to_int<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, cc: RiscvPsabi<X>, signed: bool, arg: ValueId, res: Ty) -> bool {
    let (Some(fw), Some(iw)) = (soft_width(rw, arg), res.scalar_int_width()) else { return false };
    let name = alloc::format!("__fix{}{}{}", if signed { "" } else { "uns" }, kind(fw), if iw > 32 { "di" } else { "si" });
    if iw >= 32 {
        return libcall(rw, op, cc, name, &[arg], res);
    }
    let Some(vals) = call(rw, op, cc, Ok(name), &[arg], usize::MAX, &[alloc::vec![Class::X(32)]]) else { return false };
    let mut e = Emit::<X>::new(rw, op);
    let v = if iw == 1 { e.andi(vals[0], 1) } else { e.sext(vals[0], iw) };
    Cast::replace(e.rw, op, &[v]);
    true
}

/// 整数转浮点：`__float{,un}<si|di><sf|df>`；比 32 位窄的实参先按有无符号扩展到 32 位
fn from_int<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, cc: RiscvPsabi<X>, signed: bool, arg: ValueId, res: Ty) -> bool {
    let (Some(fw), Some(iw)) = (res.scalar_int_width(), rw.ssa().value(arg).ty().scalar_int_width()) else { return false };
    if !matches!(fw, 32 | 64) {
        return false;
    }
    let name = alloc::format!("__float{}{}{}", if signed { "" } else { "un" }, if iw > 32 { "di" } else { "si" }, kind(fw));
    if iw >= 32 || signed {
        return libcall(rw, op, cc, name, &[arg], res);
    }
    let mut e = Emit::<X>::new(rw, op);
    let Some(a) = e.get(arg) else { return false };
    let x = e.zext(a, iw);
    let Some(rets) = Class::parts::<X>(res) else { return false };
    let Some(vals) = call(rw, op, cc, Ok(name), &[x], usize::MAX, &[rets]) else { return false };
    if vals.len() == 1 {
        Cast::replace(rw, op, &vals);
    } else {
        Cast::replace_many(rw, op, &vals);
    }
    true
}

/// llvm.fptosi
struct FPToSI<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for FPToSI<X> {
    type Root = llvm::FPToSIOp;

    fn rewrite(&self, r: &llvm::FPToSIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        to_int(rw, op, self.cc, true, r.arg, &res)
    }
}

/// llvm.fptoui
struct FPToUI<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for FPToUI<X> {
    type Root = llvm::FPToUIOp;

    fn rewrite(&self, r: &llvm::FPToUIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        to_int(rw, op, self.cc, false, r.arg, &res)
    }
}

/// llvm.sitofp
struct SIToFP<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for SIToFP<X> {
    type Root = llvm::SIToFPOp;

    fn rewrite(&self, r: &llvm::SIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        from_int(rw, op, self.cc, true, r.arg, &res)
    }
}

/// llvm.uitofp
struct UIToFP<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for UIToFP<X> {
    type Root = llvm::UIToFPOp;

    fn rewrite(&self, r: &llvm::UIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        from_int(rw, op, self.cc, false, r.arg, &res)
    }
}

/// llvm.bitcast：两边同为整数（软件浮点换过来的）时就是原值
struct Bitcast;

impl<'a> Rule<'a> for Bitcast {
    type Root = llvm::BitcastOp;

    fn rewrite(&self, r: &llvm::BitcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if *rw.ssa().value(r.arg).ty() != *rw.ssa().cfg().interners().legacy_type(r.res) || !matches!(rw.ssa().cfg().interners().legacy_type(r.res), TypeData::Integer { .. }) {
            return false;
        }
        rw.replace(op, &[r.arg]);
        true
    }
}

/// llvm.mlir.constant：浮点字面量、结果已换成整数：放它的位
struct Constant<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Constant<X> {
    type Root = llvm::ConstantOp;

    fn rewrite(&self, r: &llvm::ConstantOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !matches!(r.value, AttrData::Float { .. }) {
            return false;
        }
        let w = match rw.ssa().cfg().interners().legacy_type(r.res) {
            TypeData::Integer { width: w @ (32 | 64), .. } => *w,
            _ => return false,
        };
        let Some(bits) = super::float::const_bits(&r.value, if w == 64 { crate::behaviors::FpWidth::F64 } else { crate::behaviors::FpWidth::F32 }) else { return false };
        let mut e = Emit::<X>::new(rw, op);
        if w > X::BITS {
            let lo = e.li(i64::from(bits as i32));
            let hi = e.li(bits >> 32);
            e.replace_pair(op, lo, hi);
            return true;
        }
        let v = e.li(bits);
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 一元 libm 函数
fn unary_libm<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, cc: RiscvPsabi<X>, name: &str, x: ValueId, res: Ty) -> bool {
    let Some(w) = soft_width(rw, x) else { return false };
    libcall(rw, op, cc, libm(name, w), &[x], res)
}

/// llvm.intr.sqrt
struct Sqrt<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for Sqrt<X> {
    type Root = llvm::SqrtOp;

    fn rewrite(&self, r: &llvm::SqrtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        unary_libm(rw, op, self.cc, "sqrt", r.in_, &res)
    }
}

/// llvm.intr.maxnum
struct MaxNum<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for MaxNum<X> {
    type Root = llvm::MaxNumOp;

    fn rewrite(&self, r: &llvm::MaxNumOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = soft_width(rw, r.a) else { return false };
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        libcall(rw, op, self.cc, libm("fmax", w), &[r.a, r.b], &res)
    }
}

/// llvm.intr.minnum
struct MinNum<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for MinNum<X> {
    type Root = llvm::MinNumOp;

    fn rewrite(&self, r: &llvm::MinNumOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = soft_width(rw, r.a) else { return false };
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        libcall(rw, op, self.cc, libm("fmin", w), &[r.a, r.b], &res)
    }
}

/// llvm.intr.fma：libm 的 `fma`
struct Fma<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for Fma<X> {
    type Root = llvm::FMAOp;

    fn rewrite(&self, r: &llvm::FMAOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = soft_width(rw, r.a) else { return false };
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        libcall(rw, op, self.cc, libm("fma", w), &[r.a, r.b, r.c], &res)
    }
}

/// llvm.intr.fmuladd：不融合，先乘后加
struct FMulAdd<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for FMulAdd<X> {
    type Root = llvm::FMulAddOp;

    fn rewrite(&self, r: &llvm::FMulAddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = soft_width(rw, r.a) else { return false };
        let cc = self.cc;
        let Some(rets) = Class::parts::<X>(rw.ssa().cfg().interners().legacy_type(r.res)) else { return false };
        let Some(prod) = call(rw, op, cc, Ok(alloc::format!("__mul{}3", kind(w))), &[r.a, r.b], usize::MAX, &[rets.clone()]) else { return false };
        // 积（一个或一对寄存器）作前几个实参
        let mut args = prod;
        args.push(r.c);
        let Some(vals) = call(rw, op, cc, Ok(alloc::format!("__add{}3", kind(w))), &args, usize::MAX, &[rets]) else { return false };
        if vals.len() == 1 {
            Cast::replace(rw, op, &vals);
        } else {
            Cast::replace_many(rw, op, &vals);
        }
        true
    }
}

/// 登记本文件的规则（硬件有的浮点类型不会是整数，这些规则不匹配）
pub(super) fn register<X: RvXlen>(t: &mut RuleTable, cc: RiscvPsabi<X>) {
    t.add(FAdd { cc }).add(FSub { cc }).add(FMul { cc }).add(FDiv { cc }).add(FRem { cc }).add(FNeg::<X> { _x: core::marker::PhantomData }).add(FAbs::<X> { _x: core::marker::PhantomData }).add(CopySign::<X> { _x: core::marker::PhantomData });
    t.add(FCmp { cc }).add(FPExt { cc }).add(FPTrunc { cc }).add(FPToSI { cc }).add(FPToUI { cc }).add(SIToFP { cc }).add(UIToFP { cc });
    t.add(Bitcast).add(Constant::<X> { _x: core::marker::PhantomData }).add(Sqrt { cc }).add(MaxNum { cc }).add(MinNum { cc }).add(Fma { cc }).add(FMulAdd { cc });
}
