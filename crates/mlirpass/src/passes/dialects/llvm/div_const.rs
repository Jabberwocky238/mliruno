//! `DivByConstant`（`llvm-div-by-constant`）：常量除数的无符号除法 / 取余改成乘法加移位（LLVM 在选指令时由
//! `TargetLowering::BuildUDIV` 做；这里没有 DAG，放在选指令前的最后一步）。
//!
//! - 位宽 ≤ 32：被除数零扩展到 64 位，乘以魔数后右移（Hacker's Delight `magicu2`）；魔数要 w+1 位时用
//!   `t = (x·M) >> w; q = (((x - t) >> 1) + t) >> (s - 1)`。
//! - 位宽 33..=64：要乘法的高半（`umulh`）：`hi = trunc((zext₁₂₈ x · M) >> 64)`，选指令时 `zext` 的高半已知为 0，
//!   i128 乘法只剩 `mul` + `umulh`，低半没人用删掉；其余同上（修正式里的移位都在原位宽上做）。
//! - `urem x, d` = `x - (x / d)·d`；同一 `x / d` 的商由随后的 CSE 合并（同 LLVM `DivRemPairs` 把取余拆成乘减）。
//! - 除数是 0、1、2 的幂（instcombine 已改成移位 / 与）或位宽 > 64 的不动。

use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, Str, Traits, Type};
use mlirformat::dialects::llvm;
use mlirformat::{At, Exec, SsaCfg};

use super::super::super::conversions::Build;
use super::instcombine::{cint, width};
use crate::passes::manager::{isolated_children, run_each};
use crate::{Pass, PassCx, PassError};

/// 常量除数的除法改乘法
#[derive(Default)]
pub struct DivByConstant;

impl DivByConstant {
    pub fn new() -> Self {
        Self
    }
}

/// 无符号除以 `d` 的魔数（`w` 位，`1 < d < 2^w` 且不是 2 的幂）：(乘数 M（低 w 位）, 要不要加法修正, 移位 s)
fn magic(d: u64, w: u32) -> (u64, bool, u32) {
    let d = u128::from(d);
    let two_w = 1u128 << w;
    let half = 1u128 << (w - 1);
    let mask = two_w - 1;
    let nc = (two_w - 1) - ((two_w - d) % d);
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

/// 按魔数算 `x / d`（`x < 2^w`），用来核对
#[cfg(test)]
fn eval(x: u64, d: u64, w: u32) -> u64 {
    let (m, add, s) = magic(d, w);
    if add {
        let t = (x * m) >> w;
        (((x - t) >> 1) + t) >> (s - 1)
    } else {
        (x * m) >> (w + s)
    }
}

impl DivByConstant {
    /// 位宽 `w`（33..=64）的 `x / d`：魔数乘法的高半经 i128 乘法取（选指令时成 `umulh`）
    #[allow(clippy::too_many_arguments)]
    fn wide_quotient(b: &mut Build<'_, '_>, x: mlircontext::ValueId, m: u64, add: bool, s: u32, w: u32, ty: &Type<'static>, at: At) -> mlircontext::ValueId {
        let i128 = Type::int(128);
        let k = |b: &mut Build<'_, '_>, v: u128, t: &Type<'static>| {
            b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{v}")), ty: Some(t.clone()) }, res: t.clone(), ..Default::default() }, at)
        };
        let x128 = b.value(&llvm::ZExtOp { arg: x, res: i128.clone(), ..Default::default() }, at);
        let mc = k(b, u128::from(m), &i128);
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
        for o in ops {
            let (x, d, res, rem) = if let Some(u) = ssa.op(o).get::<llvm::UDivOp>() {
                (u.lhs, u.rhs, u.res.clone(), false)
            } else if let Some(u) = ssa.op(o).get::<llvm::URemOp>() {
                (u.lhs, u.rhs, u.res.clone(), true)
            } else {
                continue;
            };
            let Some(w) = width(&res).filter(|&w| (2..=64).contains(&w)) else { continue };
            let Some(dv) = cint(ssa, d) else { continue };
            if dv < 2 || u128::from(dv) >= 1u128 << w || dv.is_power_of_two() {
                continue;
            }
            let (m, add, s) = magic(dv, w);
            let mut b = Build::new(ssa, cx.dialects());
            let at = At::Before(o);
            if w > 32 {
                let q = Self::wide_quotient(&mut b, x, m, add, s, w, &res, at);
                let out = if rem {
                    let qd = b.value(&llvm::MulOp { lhs: q, rhs: d, res: res.clone(), ..Default::default() }, at);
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
            let x64 = b.value(&llvm::ZExtOp { arg: x, res: Type::int(64), ..Default::default() }, at);
            let mc = k64(&mut b, m);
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
                let qd = b.value(&llvm::MulOp { lhs: q, rhs: d, res: res.clone(), ..Default::default() }, at);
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

    /// 魔数：8 位全部除数、16 位一批除数逐个核对全部被除数；32 位核对边界与一批伪随机值
    #[test]
    fn magic_numbers() {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut check_all = |w: u32, d: u64| {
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
    }
}
