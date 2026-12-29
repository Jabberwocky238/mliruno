//! RISC-V psABI（标量部分）

use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::BitWide;

use crate::{ABI, AbiArgs, AbiCall, AbiClass, AbiLoc};

/// 浮点调用约定：浮点实参 / 返回值放浮点寄存器的最大宽度（FLEN）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FloatAbi {
    /// 不用浮点寄存器传参（ilp32 / lp64）
    Soft,
    /// `f32` 放浮点寄存器（ilp32f / lp64f）
    Single,
    /// `f32`、`f64` 放浮点寄存器（ilp32d / lp64d）
    #[default]
    Double,
}

/// RISC-V psABI：XLEN 是类型参数 `X`（位宽 [`BitWide`]），浮点约定是 [`FloatAbi`]（lp64 / lp64f / lp64d、ilp32 / ilp32f / ilp32d）。
///
/// - 整数依次放 `a0`–`a7`，用完放栈上（每个占 XLEN/8 字节）。两倍 XLEN 宽的整数占两个位置（低半在前）：只剩 `a7` 时
///   低半在 `a7`、高半在栈上；整个在栈上时按两倍 XLEN 对齐。变参里的这种整数放在对齐的一对寄存器里（从偶数号开始）。
/// - 浮点（不比 FLEN 宽、不是变参）依次放 `fa0`–`fa7`；浮点寄存器用完、比 FLEN 宽或是变参的，按同样大小的整数传：
///   放得进一个整数寄存器时按位放进去（[`AbiLoc::Gpr`]），RV32 的 `f64` 同两倍 XLEN 宽的整数（一个部分占两个位置）。
/// - 半精度：硬浮点约定放浮点寄存器（NaN-boxing），否则同整数。
/// - 返回值同第一个实参的分法，只用 `a0`/`a1`、`fa0`/`fa1`，不上栈；放不下由调用方改用 `sret`（地址在 `a0`）。
#[derive(Debug)]
pub struct RiscvPsabi<X> {
    xlen: PhantomData<fn() -> X>,
    float: FloatAbi,
}

impl<X> Clone for RiscvPsabi<X> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<X> Copy for RiscvPsabi<X> {}

impl<X> PartialEq for RiscvPsabi<X> {
    fn eq(&self, other: &Self) -> bool {
        self.float == other.float
    }
}

impl<X> Eq for RiscvPsabi<X> {}

impl<X> Default for RiscvPsabi<X> {
    fn default() -> Self {
        Self::DOUBLE
    }
}

impl<X> RiscvPsabi<X> {
    /// lp64 / ilp32
    pub const SOFT: Self = Self::new(FloatAbi::Soft);
    /// lp64f / ilp32f
    pub const SINGLE: Self = Self::new(FloatAbi::Single);
    /// lp64d / ilp32d
    pub const DOUBLE: Self = Self::new(FloatAbi::Double);

    /// 浮点约定 `float`
    pub const fn new(float: FloatAbi) -> Self {
        Self { xlen: PhantomData, float }
    }

    /// 浮点约定
    pub const fn float(self) -> FloatAbi {
        self.float
    }

    /// 浮点部分 `c` 能不能放浮点寄存器
    const fn in_fpr(self, c: AbiClass) -> bool {
        matches!((c, self.float), (AbiClass::F32, FloatAbi::Single | FloatAbi::Double) | (AbiClass::F64, FloatAbi::Double))
    }
}

/// 参数寄存器的个数（`a0`–`a7`、`fa0`–`fa7`）
const ARG_REGS: u8 = 8;
/// 返回值寄存器的个数（`a0`/`a1`、`fa0`/`fa1`）
const RET_REGS: u8 = 2;

impl<X: BitWide> RiscvPsabi<X> {
    /// 整数、浮点寄存器各有 `regs` 个；下标 ≥ `fixed` 的是变参；要上栈而 `stack` 为假（返回值）时为 `None`
    fn assign(self, vals: &[Vec<AbiClass>], regs: u8, fixed: usize, stack: bool) -> Option<AbiArgs> {
        let slot = i64::from(X::BITS / 8);
        let (mut xi, mut fi) = (0u8, 0u8);
        let mut out = AbiArgs::default();
        let on_stack = |out: &mut AbiArgs, size: i64, align: i64| stack.then(|| out.push_stack(size, align));
        for (i, parts) in vals.iter().enumerate() {
            let variadic = i >= fixed;
            let ls = match parts[..] {
                [c @ (AbiClass::F32 | AbiClass::F64)] if !variadic && self.in_fpr(c) && fi < regs => {
                    fi += 1;
                    alloc::vec![AbiLoc::Fpr(9 + fi)]
                }
                // 按整数传的浮点：放得进一个通用寄存器的（RV64 的 f32 / f64，RV32 的 f32）
                [c @ (AbiClass::F32 | AbiClass::F64)] if c == AbiClass::F32 || 64 <= X::BITS => {
                    if xi < regs {
                        xi += 1;
                        alloc::vec![AbiLoc::Gpr(9 + xi)]
                    } else {
                        alloc::vec![AbiLoc::Stack(on_stack(&mut out, slot, slot)?)]
                    }
                }
                [AbiClass::Half] if !variadic && self.float != FloatAbi::Soft && fi < regs => {
                    fi += 1;
                    alloc::vec![AbiLoc::Fpr(9 + fi)]
                }
                [AbiClass::Int(_) | AbiClass::Half] => {
                    if xi < regs {
                        xi += 1;
                        alloc::vec![AbiLoc::Gpr(9 + xi)]
                    } else {
                        alloc::vec![AbiLoc::Stack(on_stack(&mut out, slot, slot)?)]
                    }
                }
                // 两倍 XLEN 宽：整数对，或 RV32 按整数传的 f64
                [AbiClass::Int(_), AbiClass::Int(_)] | [AbiClass::F64] => {
                    if variadic && xi % 2 == 1 && xi < regs {
                        xi += 1;
                    }
                    if xi + 2 <= regs {
                        xi += 2;
                        alloc::vec![AbiLoc::Gpr(8 + xi), AbiLoc::Gpr(9 + xi)]
                    } else if xi + 1 == regs {
                        xi += 1;
                        alloc::vec![AbiLoc::Gpr(9 + xi), AbiLoc::Stack(on_stack(&mut out, slot, slot)?)]
                    } else {
                        let at = on_stack(&mut out, 2 * slot, 2 * slot)?;
                        alloc::vec![AbiLoc::Stack(at), AbiLoc::Stack(at + slot)]
                    }
                }
                _ => return None,
            };
            out.locs.push(ls);
        }
        out.gprs = xi;
        Some(out)
    }
}

impl<X: BitWide> ABI for RiscvPsabi<X> {
    const GPR_ARGS: u8 = ARG_REGS;

    fn gpr_arg(self, i: u8) -> u8 {
        10 + i
    }

    fn args(self, vals: &[Vec<AbiClass>], call: AbiCall) -> Option<AbiArgs> {
        self.assign(vals, ARG_REGS, call.fixed.unwrap_or(usize::MAX), true)
    }

    fn rets(self, vals: &[Vec<AbiClass>]) -> Option<Vec<Vec<AbiLoc>>> {
        self.assign(vals, RET_REGS, usize::MAX, false).map(|a| a.locs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use AbiClass::{F32, F64, Int};
    use AbiLoc::{Fpr, Gpr, Stack};
    use crate::dialects::riscv::{Rv32, Rv64};

    #[test]
    fn floats_by_abi() {
        let vals = [alloc::vec![F64], alloc::vec![F32]];
        assert_eq!(RiscvPsabi::<Rv64>::DOUBLE.args(&vals, AbiCall::default()).unwrap().locs, [[Fpr(10)], [Fpr(11)]]);
        assert_eq!(RiscvPsabi::<Rv64>::SOFT.args(&vals, AbiCall::default()).unwrap().locs, [[Gpr(10)], [Gpr(11)]]);
        // ilp32f：f64 按一对整数传
        assert_eq!(RiscvPsabi::<Rv32>::SINGLE.args(&vals, AbiCall::default()).unwrap().locs, [alloc::vec![Gpr(10), Gpr(11)], alloc::vec![Fpr(10)]]);
    }

    #[test]
    fn pair_split_and_variadic_even() {
        let mut vals: Vec<_> = (0..7).map(|_| alloc::vec![Int(32)]).collect();
        vals.push(alloc::vec![Int(32), Int(32)]);
        let a = RiscvPsabi::<Rv32>::DOUBLE.args(&vals, AbiCall::default()).unwrap();
        assert_eq!(a.locs[7], [Gpr(17), Stack(0)]);
        let v = RiscvPsabi::<Rv32>::DOUBLE.args(&[alloc::vec![Int(32)], alloc::vec![Int(32), Int(32)]], AbiCall { fixed: Some(1), sret: false }).unwrap();
        assert_eq!(v.locs[1], [Gpr(12), Gpr(13)]);
    }

    #[test]
    fn rets_never_on_stack() {
        assert!(RiscvPsabi::<Rv64>::DOUBLE.rets(&alloc::vec![alloc::vec![Int(64)]; 3]).is_none());
        assert_eq!(RiscvPsabi::<Rv64>::DOUBLE.rets(&[alloc::vec![Int(64), Int(64)]]).unwrap(), [[Gpr(10), Gpr(11)]]);
    }
}
