//! `DivByConstant`（`llvm-div-by-constant`）：常量除数的无符号除法 / 取余改成乘法加移位（LLVM 在选指令时由
//! `TargetLowering::BuildUDIV` 做；这里没有 DAG，放在选指令前的最后一步）。
//!
//! - 位宽 ≤ 32：被除数零扩展到 64 位，乘以魔数后右移（Hacker's Delight `magicu2`）；魔数要 w+1 位时用
//!   `t = (x·M) >> w; q = (((x - t) >> 1) + t) >> (s - 1)`。
//! - 位宽 33..=64：要乘法的高半（`umulh`）：`hi = trunc((zext₁₂₈ x · M) >> 64)`，选指令时 `zext` 的高半已知为 0，
//!   i128 乘法只剩 `mul` + `umulh`，低半没人用删掉；其余同上（修正式里的移位都在原位宽上做）。
//! - `urem x, d` = `x - (x / d)·d`；同一 `x / d` 的商由随后的 CSE 合并（同 LLVM `DivRemPairs` 把取余拆成乘减）。
//! - 除数是 0、1、2 的幂（instcombine 已改成移位 / 与）或位宽 > 64 的不动。
//! - 有符号（`sdiv` / `srem`，同 LLVM `BuildSDIV`，Hacker's Delight 10-1）：`q = mulhs(x, M)`，除数为正而 M 为负时 `q += x`、
//!   除数为负而 M 为正时 `q -= x`，再算术右移 s，最后加上符号位（`q += q >>> (w-1)`）。位宽 ≤ 32 在 64 位里算；
//!   33..=64 位的乘法高半经 i128（两边都是 `sext` 来的，选指令时成 `smulh`）。|d| 是 2 的幂时（同 `BuildSDIVPow2`）：
//!   `q = (x + ((x >>a (w-1)) >>l (w-k))) >>a k`，除数为负再取负。`srem x, d` = `x - (x / d)·d`。除数 0、±1 不动。

use alloc::vec::Vec;

use mlircontext::{Attribute, IntoStatic, OpId, Str, Traits, Type, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::{At, Exec, SsaCfg};

use super::super::super::conversions::Build;
use super::instcombine::{cint, width};
use crate::passes::manager::{isolated_children, run_each};
use crate::{Pass, PassCx, PassError};

/// 常量除数的除法改乘法
pub struct DivByConstant {
    /// 试验开关 MLIRUNO_EXP_REMSHL（见 [`times_const`]），建 pass 时读一次
    remshl: bool,
}

impl Default for DivByConstant {
    fn default() -> Self {
        Self { remshl: std::env::var_os("MLIRUNO_EXP_REMSHL").is_some() }
    }
}

impl DivByConstant {
    pub fn new() -> Self {
        Self::default()
    }
}

/// 无符号除以 `d` 的魔数（`w` 位，`1 < d < 2^w` 且不是 2 的幂）：(乘数 M（低 w 位）, 要不要加法修正, 移位 s)
fn magic(d: u64, w: u32) -> (u64, bool, u32) {
    magic_lz(d, w, 0)
}

/// 同 [`magic`]，但被除数已知有 `lz` 个前导 0（只到 2^(w-lz) - 1，LLVM UnsignedDivisionByConstantInfo 的 LeadingZeros）
fn magic_lz(d: u64, w: u32, lz: u32) -> (u64, bool, u32) {
    let d = u128::from(d);
    let two_w = 1u128 << w;
    let half = 1u128 << (w - 1);
    let mask = two_w - 1;
    let nmax = (1u128 << (w - lz)) - 1;
    let nc = nmax - ((nmax + 1 - d) % d);
    let mut p = w - 1;
    let (mut q1, mut r1) = (half / nc, half - (half / nc) * nc);
    let (mut q2, mut r2) = ((half - 1) / d, (half - 1) - ((half - 1) / d) * d);
    let mut add = false;
    loop {
        p += 1;
        if r1 >= nc - r1 {
            q1 = (2 * q1 + 1) & mask;
            r1 = 2 * r1 - nc;
        } else {
            q1 = (2 * q1) & mask;
            r1 *= 2;
        }
        if r2 + 1 >= d - r2 {
            if q2 >= half - 1 {
                add = true;
            }
            q2 = (2 * q2 + 1) & mask;
            r2 = 2 * r2 + 1 - d;
        } else {
            if q2 >= half {
                add = true;
            }
            q2 = (2 * q2) & mask;
            r2 = 2 * r2 + 1;
        }
        let delta = d - 1 - r2;
        if !(p < 2 * w && (q1 < delta || (q1 == delta && r1 == 0))) {
            break;
        }
    }
    (((q2 + 1) & mask) as u64, add, p - w)
}

/// 有符号除以 `d` 的魔数（`w` 位，`|d| ≥ 2` 且不是 2 的幂，`d` 按 `w` 位有符号数给）：(乘数 M（`w` 位有符号）, 移位 s)
fn smagic(d: i64, w: u32) -> (i64, u32) {
    let two = 1u128 << (w - 1);
    let ad = u128::from(d.unsigned_abs());
    let t = two + u128::from(d < 0);
    let anc = t - 1 - t % ad;
    let mut p = w - 1;
    let (mut q1, mut r1) = (two / anc, two - (two / anc) * anc);
    let (mut q2, mut r2) = (two / ad, two - (two / ad) * ad);
    loop {
        p += 1;
        q1 *= 2;
        r1 *= 2;
        if r1 >= anc {
            q1 += 1;
            r1 -= anc;
        }
        q2 *= 2;
        r2 *= 2;
        if r2 >= ad {
            q2 += 1;
            r2 -= ad;
        }
        let delta = ad - r2;
        if !(q1 < delta || (q1 == delta && r1 == 0)) {
            break;
        }
    }
    // M = q2 + 1 当作 w 位有符号数；除数为负时取负
    let m = sign_w((q2 + 1) as u64, w);
    (if d < 0 { m.wrapping_neg() } else { m }, p - w)
}

/// `v` 的低 `w` 位当作有符号数
fn sign_w(v: u64, w: u32) -> i64 {
    let sh = 64 - w;
    ((v << sh) as i64) >> sh
}

/// 按有符号魔数算 `x / d`（`x`、`d` 都是 `w` 位有符号数），用来核对（同生成的代码：在 i128 里算，各步截回 w 位）
#[cfg(test)]
fn seval(x: i64, d: i64, w: u32) -> i64 {
    let wrap = |v: i128| sign_w(v as u64, w);
    let k = d.unsigned_abs();
    if k.is_power_of_two() {
        let k = k.trailing_zeros();
        let bias = ((wrap(i128::from(x) >> (w - 1)) as u64 & mask(w)) >> (w - k)) as i64;
        let q = wrap(i128::from(wrap(i128::from(x) + i128::from(bias))) >> k);
        return if d < 0 { wrap(-i128::from(q)) } else { q };
    }
    let (m, s) = smagic(d, w);
    let mut q = wrap((i128::from(x) * i128::from(m)) >> w);
    if d > 0 && m < 0 {
        q = wrap(i128::from(q) + i128::from(x));
    } else if d < 0 && m > 0 {
        q = wrap(i128::from(q) - i128::from(x));
    }
    q = wrap(i128::from(q) >> s);
    wrap(i128::from(q) + i128::from(((q as u64) & mask(w)) >> (w - 1)))
}

/// 低 `w` 位全 1
/// 余数里的 q·d。验证中（MLIRUNO_EXP_REMSHL）：d = 2^k + 1 / 2^k − 1 时写成 (q << k) ± q（同 LLVM 选指令把乘小常量拆成移位加减；
/// aarch64 出一条带移位的 add / sub，不占乘法器）——ops sdiv_const 每个元素 x % 3 的 msub 是第三次乘法，LLVM 只有两次 smulh
fn times_const(b: &mut Build<'_, '_>, q: mlircontext::ValueId, d: mlircontext::ValueId, dv: i128, res: &Type<'static>, at: At, remshl: bool) -> mlircontext::ValueId {
    if remshl && dv > 2 {
        for (k, plus) in [(dv - 1, true), (dv + 1, false)] {
            if k > 0 && (k as u128).is_power_of_two() && k.trailing_zeros() < 63 {
                let sh = k.trailing_zeros();
                let c = b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{sh}")), ty: Some(res.clone()) }, res: res.clone(), ..Default::default() }, at);
                let t = b.value(&llvm::ShlOp { lhs: q, rhs: c, res: res.clone(), ..Default::default() }, at);
                return if plus {
                    b.value(&llvm::AddOp { lhs: t, rhs: q, res: res.clone(), ..Default::default() }, at)
                } else {
                    b.value(&llvm::SubOp { lhs: t, rhs: q, res: res.clone(), ..Default::default() }, at)
                };
            }
        }
    }
    b.value(&llvm::MulOp { lhs: q, rhs: d, res: res.clone(), ..Default::default() }, at)
}

fn mask(w: u32) -> u64 {
    if w >= 64 { u64::MAX } else { (1u64 << w) - 1 }
}

/// 按魔数算 `x / d`（`x < 2^w`），用来核对
#[cfg(test)]
fn eval(x: u64, d: u64, w: u32) -> u64 {
    let (pre, m, add, s) = udiv_plan(d, w);
    let (x, m) = (u128::from(x >> pre), u128::from(m));
    (if add {
        let t = (x * m) >> w;
        (((x - t) >> 1) + t) >> (s - 1)
    } else {
        (x * m) >> (w + s)
    }) as u64
}

/// 无符号除以 `d`（`w` 位）的做法：(被除数先右移几位, 乘数, 要不要加法修正, 移位)。要修正且 `d` 是偶数时，同 LLVM BuildUDIV
/// 先把被除数右移 d 的末尾 0 的个数 z，按"被除数有 z 个前导 0"重算 d >> z 的魔数，多半就不用修正了（除以 100：
/// `lsr 2; umulh; lsr 2`，不用 umulh / sub / add lsr 1 / lsr）
fn udiv_plan(d: u64, w: u32) -> (u32, u64, bool, u32) {
    let (m, add, s) = magic(d, w);
    let z = d.trailing_zeros();
    if add && z > 0 {
        let (m2, add2, s2) = magic_lz(d >> z, w, z);
        if !add2 {
            return (z, m2, false, s2);
        }
    }
    (0, m, add, s)
}

impl DivByConstant {
    /// `vector<4xi32>` 的 `x / d`、`x % d`（`d` 是各道相同的常量，循环向量化铺出来的 insertelement + shufflevector）：
    /// 同标量的魔数乘法：两半各自零扩展相乘（选指令成 umull / umull2），取乘积高 32 位（uzp2），再按修正式右移；取余再乘减。
    /// 不是这个形状为 `None`
    #[allow(clippy::too_many_arguments)]
    fn vector_quotient(ssa: &mut SsaCfg<'_>, cx: PassCx<'_>, o: OpId, x: ValueId, d: ValueId, res: &Type<'static>, rem: bool) -> Option<ValueId> {
        let (n, elem) = crate::alias::fixed_vector(res)?;
        // 只做 vector<4xi32>（128 位，uzp2 取高半）
        let w = width(elem).filter(|&w| w == 32 && n == 4)?;
        let elem = elem.clone().into_static();
        let sh = ssa.value(d).defining::<llvm::ShuffleVectorOp>()?;
        let ins = ssa.value(sh.v1).defining::<llvm::InsertElementOp>()?;
        let Attribute::DenseArray { values, .. } = &sh.mask else { return None };
        if !values.iter().all(|v| v.trim() == "0") || cint(ssa, ins.position) != Some(0) {
            return None;
        }
        let dv = cint(ssa, ins.value)?;
        if dv < 2 || u128::from(dv) >= 1u128 << w || dv.is_power_of_two() {
            return None;
        }
        let (m, add, s) = magic(dv, w);
        let mut b = Build::new(ssa, cx.dialects());
        let at = At::Before(o);
        let half_t = Type::vector(&[2], &[], elem.clone());
        let wide = Type::vector(&[2], &[], Type::int(64));
        let k = |b: &mut Build<'_, '_>, vt: &Type<'static>, v: u64| {
            let c = b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{v}")), ty: Some(elem.clone()) }, res: elem.clone(), ..Default::default() }, at);
            super::loop_vectorize::splat(b, c, vt, at)
        };
        let shuffle = |b: &mut Build<'_, '_>, v1: ValueId, v2: ValueId, lanes: &[u32], res: &Type<'static>| {
            let mask = Attribute::DenseArray { ty: Type::int(32), values: lanes.iter().map(|l| Str::from(alloc::format!("{l}"))).collect::<Vec<_>>().into_boxed_slice() };
            b.value(&llvm::ShuffleVectorOp { v1, v2, mask, res: res.clone(), ..Default::default() }, at)
        };
        // (x · M) 的高 32 位：两半各自零扩展相乘（umull / umull2），按 32 位道看取奇数道（uzp2），同 LLVM
        // 魔数铺成 128 位的 vector<4xi32> 再取低半（同 x 的两半）：选指令不认 vector<2xi32> 的 poison
        // 魔数也按同一半取（高半乘积两边都取 [2, 3]）：选指令的 umull2 要两边都是高半；混着取（x 高半 × 魔数低半）
        // 认不出，64 位向量乘退成逐道标量乘（op_div32_const 每个子向量多出 fmov ×4 + mul ×2）
        let m4 = k(&mut b, res, m);
        let mut prods = Vec::new();
        for lanes in [[0, 1], [2, 3]] {
            let mn = shuffle(&mut b, m4, m4, &lanes, &half_t);
            let mw = b.value(&llvm::ZExtOp { arg: mn, res: wide.clone(), ..Default::default() }, at);
            let h = shuffle(&mut b, x, x, &lanes, &half_t);
            let hw = b.value(&llvm::ZExtOp { arg: h, res: wide.clone(), ..Default::default() }, at);
            let p = b.value(&llvm::MulOp { lhs: hw, rhs: mw, res: wide.clone(), ..Default::default() }, at);
            prods.push(b.value(&llvm::BitcastOp { arg: p, res: res.clone(), ..Default::default() }, at));
        }
        let t = shuffle(&mut b, prods[0], prods[1], &[1, 3, 5, 7], res);
        let q = if add {
            let diff = b.value(&llvm::SubOp { lhs: x, rhs: t, res: res.clone(), ..Default::default() }, at);
            let c1 = k(&mut b, res, 1);
            let half = b.value(&llvm::LShrOp { lhs: diff, rhs: c1, res: res.clone(), ..Default::default() }, at);
            let sum = b.value(&llvm::AddOp { lhs: half, rhs: t, res: res.clone(), ..Default::default() }, at);
            let cs = k(&mut b, res, u64::from(s - 1));
            b.value(&llvm::LShrOp { lhs: sum, rhs: cs, res: res.clone(), ..Default::default() }, at)
        } else if s == 0 {
            t
        } else {
            let cs = k(&mut b, res, u64::from(s));
            b.value(&llvm::LShrOp { lhs: t, rhs: cs, res: res.clone(), ..Default::default() }, at)
        };
        if !rem {
            return Some(q);
        }
        let qd = b.value(&llvm::MulOp { lhs: q, rhs: d, res: res.clone(), ..Default::default() }, at);
        Some(b.value(&llvm::SubOp { lhs: x, rhs: qd, res: res.clone(), ..Default::default() }, at))
    }

    /// 位宽 `w`（33..=64）的 `x / d`：魔数乘法的高半经 i128 乘法取（选指令时成 `umulh`）
    #[allow(clippy::too_many_arguments)]
    /// 魔数乘数建在 `cat`（函数入口）：多条 mov/movk 的常量不留在循环里每圈重算，交给 llvm-remat-constants 放到循环外
    fn wide_quotient(b: &mut Build<'_, '_>, x: mlircontext::ValueId, m: u64, add: bool, s: u32, w: u32, ty: &Type<'static>, at: At, cat: At) -> mlircontext::ValueId {
        let i128 = Type::int(128);
        let k = |b: &mut Build<'_, '_>, v: u128, t: &Type<'static>| {
            b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{v}")), ty: Some(t.clone()) }, res: t.clone(), ..Default::default() }, at)
        };
        let x128 = b.value(&llvm::ZExtOp { arg: x, res: i128.clone(), ..Default::default() }, at);
        let mc = b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{m}")), ty: Some(i128.clone()) }, res: i128.clone(), ..Default::default() }, cat);
        let prod = b.value(&llvm::MulOp { lhs: x128, rhs: mc, res: i128.clone(), ..Default::default() }, at);
        let c = k(b, u128::from(w), &i128);
        let hi = b.value(&llvm::LShrOp { lhs: prod, rhs: c, res: i128.clone(), ..Default::default() }, at);
        let t = b.value(&llvm::TruncOp { arg: hi, res: ty.clone(), ..Default::default() }, at);
        if add {
            let diff = b.value(&llvm::SubOp { lhs: x, rhs: t, res: ty.clone(), ..Default::default() }, at);
            let c1 = k(b, 1, ty);
            let half = b.value(&llvm::LShrOp { lhs: diff, rhs: c1, res: ty.clone(), ..Default::default() }, at);
            let sum = b.value(&llvm::AddOp { lhs: half, rhs: t, res: ty.clone(), ..Default::default() }, at);
            let cs = k(b, u128::from(s - 1), ty);
            b.value(&llvm::LShrOp { lhs: sum, rhs: cs, res: ty.clone(), ..Default::default() }, at)
        } else if s == 0 {
            t
        } else {
            let cs = k(b, u128::from(s), ty);
            b.value(&llvm::LShrOp { lhs: t, rhs: cs, res: ty.clone(), ..Default::default() }, at)
        }
    }
}

impl DivByConstant {
    /// 位宽 `w` 的有符号 `x / d`（`d` 按 w 位有符号数给，|d| ≥ 2）
    #[allow(clippy::too_many_arguments)]
    /// 魔数乘数建在 `cat`（函数入口），同 [`Self::wide_quotient`]
    fn signed_quotient(b: &mut Build<'_, '_>, x: mlircontext::ValueId, d: i64, w: u32, ty: &Type<'static>, at: At, cat: At) -> mlircontext::ValueId {
        let k = |b: &mut Build<'_, '_>, v: i128, t: &Type<'static>| {
            b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{v}")), ty: Some(t.clone()) }, res: t.clone(), ..Default::default() }, at)
        };
        let ad = d.unsigned_abs();
        if ad.is_power_of_two() {
            // q = (x + ((x >>a (w-1)) >>l (w-k))) >>a k；除数为负再取负
            let kk = ad.trailing_zeros();
            let c1 = k(b, i128::from(w - 1), ty);
            let sign = b.value(&llvm::AShrOp { lhs: x, rhs: c1, res: ty.clone(), ..Default::default() }, at);
            let c2 = k(b, i128::from(w - kk), ty);
            let bias = b.value(&llvm::LShrOp { lhs: sign, rhs: c2, res: ty.clone(), ..Default::default() }, at);
            let sum = b.value(&llvm::AddOp { lhs: x, rhs: bias, res: ty.clone(), ..Default::default() }, at);
            let ck = k(b, i128::from(kk), ty);
            let q = b.value(&llvm::AShrOp { lhs: sum, rhs: ck, res: ty.clone(), ..Default::default() }, at);
            if d > 0 {
                return q;
            }
            let z = k(b, 0, ty);
            return b.value(&llvm::SubOp { lhs: z, rhs: q, res: ty.clone(), ..Default::default() }, at);
        }
        let (m, s) = smagic(d, w);
        // 乘法高半：位宽 ≤ 32 在 64 位里乘、算术右移 w；更宽的经 i128（魔数也写成 sext 来的，选指令认成 smulh）
        let (t, wt, tty) = if w <= 32 {
            let i64t = Type::int(64);
            let x64 = b.value(&llvm::SExtOp { arg: x, res: i64t.clone(), ..Default::default() }, at);
            let mc = b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{m}")), ty: Some(i64t.clone()) }, res: i64t.clone(), ..Default::default() }, cat);
            let prod = b.value(&llvm::MulOp { lhs: x64, rhs: mc, res: i64t.clone(), ..Default::default() }, at);
            let cw = k(b, i128::from(w), &i64t);
            let hi = b.value(&llvm::AShrOp { lhs: prod, rhs: cw, res: i64t.clone(), ..Default::default() }, at);
            (hi, 64u32, i64t)
        } else {
            let i128t = Type::int(128);
            let x128 = b.value(&llvm::SExtOp { arg: x, res: i128t.clone(), ..Default::default() }, at);
            let m64 = b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{}", sign_w(m as u64, w))), ty: Some(ty.clone()) }, res: ty.clone(), ..Default::default() }, cat);
            let m128 = b.value(&llvm::SExtOp { arg: m64, res: i128t.clone(), ..Default::default() }, at);
            let prod = b.value(&llvm::MulOp { lhs: x128, rhs: m128, res: i128t.clone(), ..Default::default() }, at);
            let cw = k(b, i128::from(w), &i128t);
            let hi = b.value(&llvm::LShrOp { lhs: prod, rhs: cw, res: i128t.clone(), ..Default::default() }, at);
            let t = b.value(&llvm::TruncOp { arg: hi, res: ty.clone(), ..Default::default() }, at);
            (t, w, ty.clone())
        };
        // 修正在 `tty`（i64，或原位宽）上做：x 也换到那个宽度
        let xx = if wt == w { x } else { b.value(&llvm::SExtOp { arg: x, res: tty.clone(), ..Default::default() }, at) };
        let mut q = t;
        if d > 0 && m < 0 {
            q = b.value(&llvm::AddOp { lhs: q, rhs: xx, res: tty.clone(), ..Default::default() }, at);
        } else if d < 0 && m > 0 {
            q = b.value(&llvm::SubOp { lhs: q, rhs: xx, res: tty.clone(), ..Default::default() }, at);
        }
        if s > 0 {
            let cs = k(b, i128::from(s), &tty);
            q = b.value(&llvm::AShrOp { lhs: q, rhs: cs, res: tty.clone(), ..Default::default() }, at);
        }
        let cl = k(b, i128::from(wt - 1), &tty);
        let sign = b.value(&llvm::LShrOp { lhs: q, rhs: cl, res: tty.clone(), ..Default::default() }, at);
        q = b.value(&llvm::AddOp { lhs: q, rhs: sign, res: tty.clone(), ..Default::default() }, at);
        if wt == w { q } else { b.value(&llvm::TruncOp { arg: q, res: ty.clone(), ..Default::default() }, at) }
    }
}

impl Pass for DivByConstant {
    fn name(&self) -> &str {
        "llvm-div-by-constant"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            let children = isolated_children(ctx, ssa, op);
            return run_each(self, cx, ssa, children, exec);
        }
        let ops: Vec<OpId> = ssa.op(op).preorder().skip(1).collect();
        // 魔数乘数建在函数入口块开头（支配所有用处）；每次现取（入口块的第一个 op 可能就是刚换掉的除法）
        let Some(entry) = ssa.op(op).regions().first().and_then(|&r| ssa.region(r).blocks().first().copied()) else { return Ok(()) };
        for o in ops {
            let Some(first) = ssa.block(entry).first_op() else { break };
            let cat = At::Before(first);
            if let Some((x, d, res, rem)) = ssa.op(o).get::<llvm::SDivOp>().map(|u| (u.lhs, u.rhs, u.res.clone(), false)).or_else(|| ssa.op(o).get::<llvm::SRemOp>().map(|u| (u.lhs, u.rhs, u.res.clone(), true))) {
                let Some(w) = width(&res).filter(|&w| (2..=64).contains(&w)) else { continue };
                let Some(dv) = cint(ssa, d) else { continue };
                let dv = sign_w(dv, w);
                if dv.unsigned_abs() < 2 {
                    continue;
                }
                let mut b = Build::new(ssa, cx.dialects());
                let at = At::Before(o);
                let q = Self::signed_quotient(&mut b, x, dv, w, &res, at, cat);
                let out = if rem {
                    let qd = times_const(&mut b, q, d, i128::from(dv), &res, at, self.remshl);
                    b.value(&llvm::SubOp { lhs: x, rhs: qd, res: res.clone(), ..Default::default() }, at)
                } else {
                    q
                };
                let r = ssa.op(o).result(0);
                ssa.value_mut(r).replace_all_uses(out);
                ssa.op_mut(o).erase();
                continue;
            }
            let (x, d, res, rem) = if let Some(u) = ssa.op(o).get::<llvm::UDivOp>() {
                (u.lhs, u.rhs, u.res.clone(), false)
            } else if let Some(u) = ssa.op(o).get::<llvm::URemOp>() {
                (u.lhs, u.rhs, u.res.clone(), true)
            } else {
                continue;
            };
            if crate::alias::fixed_vector(&res).is_some() {
                if let Some(out) = Self::vector_quotient(ssa, cx, o, x, d, &res, rem) {
                    let r = ssa.op(o).result(0);
                    ssa.value_mut(r).replace_all_uses(out);
                    ssa.op_mut(o).erase();
                }
                continue;
            }
            let Some(w) = width(&res).filter(|&w| (2..=64).contains(&w)) else { continue };
            let Some(dv) = cint(ssa, d) else { continue };
            if dv < 2 || u128::from(dv) >= 1u128 << w || dv.is_power_of_two() {
                continue;
            }
            let (pre, m, add, s) = udiv_plan(dv, w);
            let mut b = Build::new(ssa, cx.dialects());
            let at = At::Before(o);
            // 求商用的被除数（偶数除数先右移，见 udiv_plan）；取余仍用原来的 x
            let xq = if pre > 0 {
                let c = b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{pre}")), ty: Some(res.clone()) }, res: res.clone(), ..Default::default() }, at);
                b.value(&llvm::LShrOp { lhs: x, rhs: c, res: res.clone(), ..Default::default() }, at)
            } else {
                x
            };
            if w > 32 {
                let q = Self::wide_quotient(&mut b, xq, m, add, s, w, &res, at, cat);
                let out = if rem {
                    let qd = times_const(&mut b, q, d, i128::from(dv), &res, at, self.remshl);
                    b.value(&llvm::SubOp { lhs: x, rhs: qd, res: res.clone(), ..Default::default() }, at)
                } else {
                    q
                };
                let r = ssa.op(o).result(0);
                ssa.value_mut(r).replace_all_uses(out);
                ssa.op_mut(o).erase();
                continue;
            }
            let k64 = |b: &mut Build<'_, '_>, v: u64| b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{v}")), ty: Some(Type::int(64)) }, res: Type::int(64), ..Default::default() }, at);
            let x64 = b.value(&llvm::ZExtOp { arg: xq, res: Type::int(64), ..Default::default() }, at);
            let mc = b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{m}")), ty: Some(Type::int(64)) }, res: Type::int(64), ..Default::default() }, cat);
            let prod = b.value(&llvm::MulOp { lhs: x64, rhs: mc, res: Type::int(64), ..Default::default() }, at);
            let q64 = if add {
                let cw = k64(&mut b, u64::from(w));
                let t = b.value(&llvm::LShrOp { lhs: prod, rhs: cw, res: Type::int(64), ..Default::default() }, at);
                let diff = b.value(&llvm::SubOp { lhs: x64, rhs: t, res: Type::int(64), ..Default::default() }, at);
                let c1 = k64(&mut b, 1);
                let half = b.value(&llvm::LShrOp { lhs: diff, rhs: c1, res: Type::int(64), ..Default::default() }, at);
                let sum = b.value(&llvm::AddOp { lhs: half, rhs: t, res: Type::int(64), ..Default::default() }, at);
                let cs = k64(&mut b, u64::from(s - 1));
                b.value(&llvm::LShrOp { lhs: sum, rhs: cs, res: Type::int(64), ..Default::default() }, at)
            } else {
                let cs = k64(&mut b, u64::from(w + s));
                b.value(&llvm::LShrOp { lhs: prod, rhs: cs, res: Type::int(64), ..Default::default() }, at)
            };
            let q = b.value(&llvm::TruncOp { arg: q64, res: res.clone(), ..Default::default() }, at);
            let out = if rem {
                let qd = times_const(&mut b, q, d, i128::from(dv), &res, at, self.remshl);
                b.value(&llvm::SubOp { lhs: x, rhs: qd, res: res.clone(), ..Default::default() }, at)
            } else {
                q
            };
            let r = ssa.op(o).result(0);
            ssa.value_mut(r).replace_all_uses(out);
            ssa.op_mut(o).erase();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 有符号：8 位全部除数与被除数；16 位一批除数逐个核对全部被除数；32 / 64 位核对边界与伪随机值（含负除数、2 的幂、最小值）
    #[test]
    fn signed_magic_numbers() {
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        // 同 Rust 的 wrapping_div（w 位）
        let want = |x: i64, d: i64, w: u32| sign_w((i128::from(x) / i128::from(d)) as u64, w);
        for d in -128i64..128 {
            if d.unsigned_abs() < 2 {
                continue;
            }
            for x in -128i64..128 {
                assert_eq!(seval(x, d, 8), want(x, d, 8), "w=8 d={d} x={x}");
            }
        }
        for d in (-300i64..300).chain([32767, -32768, 1000, -1000, 10007, -10007]) {
            if d.unsigned_abs() < 2 {
                continue;
            }
            for x in -32768i64..32768 {
                assert_eq!(seval(x, d, 16), want(x, d, 16), "w=16 d={d} x={x}");
            }
        }
        for w in [32u32, 64] {
            let lo = if w == 64 { i64::MIN } else { -(1i64 << 31) };
            let hi = if w == 64 { i64::MAX } else { (1i64 << 31) - 1 };
            let ds = [3i64, -3, 5, 7, -7, 10, 25, 641, 1000, -1000, 1_000_000_007, hi, lo, lo + 1, 1 << 20, -(1 << 20), 2, -2];
            for &d in &ds {
                for x in [0i64, 1, -1, d, d.wrapping_neg(), hi, lo, lo + 1, hi - 1] {
                    let x = sign_w(x as u64, w);
                    if x == lo && d == -1 {
                        continue;
                    }
                    assert_eq!(seval(x, d, w), want(x, d, w), "w={w} d={d} x={x}");
                }
                for _ in 0..20000 {
                    let x = sign_w(next(), w);
                    assert_eq!(seval(x, d, w), want(x, d, w), "w={w} d={d} x={x}");
                }
            }
            for _ in 0..2000 {
                let d = sign_w(next(), w);
                if d.unsigned_abs() < 2 {
                    continue;
                }
                for _ in 0..50 {
                    let x = sign_w(next(), w);
                    assert_eq!(seval(x, d, w), want(x, d, w), "w={w} d={d} x={x}");
                }
            }
        }
    }

    /// 魔数：8 位全部除数、16 位一批除数逐个核对全部被除数；32 位核对边界与一批伪随机值
    /// vector<4xi32> 的降法按 32 位道算：t = (x·M) 的高 32 位（uzp2 取的），修正式全在 32 位里做，与 x / d 一致
    #[test]
    fn vector_lane_formula() {
        let mut seed = 0x1234_5678_9abc_def1u64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut ds = alloc::vec![3u64, 7, 10, 100, 641, 10000, 0x7fff_ffff, 0xffff_fffe];
        ds.extend((0..200).map(|_| (next() >> 32).max(3)));
        for d in ds {
            if d.is_power_of_two() {
                continue;
            }
            let (m, add, s) = magic(d, 32);
            let mut xs = alloc::vec![0u64, 1, d - 1, d, d + 1, 0xffff_ffff];
            xs.extend((0..200).map(|_| next() >> 32));
            for x in xs {
                let t = ((x * m) >> 32) as u32;
                let x = x as u32;
                let q = if add { ((x - t) / 2 + t) >> (s - 1) } else { t >> s };
                assert_eq!(u64::from(q), u64::from(x) / d, "x = {x}, d = {d}");
            }
        }
    }

    #[test]
    fn magic_numbers() {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let check_all = |w: u32, d: u64| {
            if d >= 3 && !d.is_power_of_two() {
                for x in 0..(1u64 << w) {
                    assert_eq!(eval(x, d, w), x / d, "w={w} d={d} x={x}");
                }
            }
        };
        for d in 3..256 {
            check_all(8, d);
        }
        for d in 3..300 {
            check_all(16, d);
        }
        for d in [65521u64, 65535, 32769, 1000, 10007] {
            check_all(16, d);
        }
        let ds = [3u64, 5, 6, 7, 10, 11, 25, 60, 100, 641, 1000, 65521, 1_000_000_007, 0xffff_fffe, 0xffff_ffff, 0x8000_0001];
        for &d in &ds {
            for x in [0u64, 1, d - 1, d, d + 1, 0x7fff_ffff, 0x8000_0000, 0xffff_fffe, 0xffff_ffff] {
                assert_eq!(eval(x, d, 32), x / d, "d={d} x={x}");
            }
            for _ in 0..20000 {
                let x = next() & 0xffff_ffff;
                assert_eq!(eval(x, d, 32), x / d, "d={d} x={x}");
            }
        }
        for _ in 0..2000 {
            let d = (next() & 0xffff_ffff).max(3);
            if d.is_power_of_two() {
                continue;
            }
            for _ in 0..50 {
                let x = next() & 0xffff_ffff;
                assert_eq!(eval(x, d, 32), x / d, "d={d} x={x}");
            }
        }
        // 64 位（含偶数除数的预移位：100、10000、1e8 是 ryu / itoa 的除数）
        for d in [3u64, 6, 10, 100, 10000, 100_000_000, 1_000_000_000_000, 7 << 40, u64::MAX - 1, u64::MAX, (1 << 63) + 1] {
            for x in [0u64, 1, d - 1, d, d.wrapping_add(1), u64::MAX, u64::MAX - 1, 1 << 63] {
                assert_eq!(eval(x, d, 64), x / d, "w=64 d={d} x={x}");
            }
            for _ in 0..20000 {
                let x = next();
                assert_eq!(eval(x, d, 64), x / d, "w=64 d={d} x={x}");
            }
        }
        // 100 走预移位、不要修正
        let (pre, _, add, _) = udiv_plan(100, 64);
        assert!(pre == 2 && !add);
    }
}
