//! AAPCS64，以及 Apple arm64 共用的分法

use alloc::vec::Vec;

use mlircontext::{ABI, AbiArgs, AbiCall, AbiClass, AbiLoc};

/// AAPCS64（Linux 等）：整数 / 指针实参依次放 `x0`–`x7`，浮点与向量放 `v0`–`v7`，用完的依次放栈上（每个 8 字节，向量 16
/// 字节、按 16 字节对齐）。两倍宽的整数占一对从偶数编号起的 `x`，放不下时整个上栈、按 16 字节对齐。`sret` 的地址在 `x8`，
/// 不占参数寄存器。变参与固定参数一样排。返回值依次放 `x0`–`x7`、`v0`–`v7`（同 LLVM 对一等聚合返回值的做法）。
/// 窄整数的高位不定，由使用方扩展
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Aapcs64;

/// 参数 / 返回值寄存器的个数（`x0`–`x7`、`v0`–`v7`）
const ARG_REGS: u8 = 8;
/// 放结果的地址（`sret`）：`x8`
const SRET_REG: u8 = 8;

impl ABI for Aapcs64 {
    const GPR_ARGS: u8 = ARG_REGS;

    fn gpr_arg(self, i: u8) -> u8 {
        i
    }

    fn args(self, vals: &[Vec<AbiClass>], call: AbiCall) -> Option<AbiArgs> {
        Some(assign(vals, call, |_| false, |_, _| 8))
    }

    fn rets(self, vals: &[Vec<AbiClass>]) -> Option<Vec<Vec<AbiLoc>>> {
        rets(vals)
    }
}

/// AAPCS64 的分法；Apple arm64 的差异由 `variadic`（第 i 个实参单独排、全上栈）与 `slot`（不是向量的部分在栈上占的
/// 字节数，第二个参数是它是变参）给出
pub(super) fn assign(vals: &[Vec<AbiClass>], call: AbiCall, variadic: impl Fn(usize) -> bool, slot: impl Fn(AbiClass, bool) -> i64) -> AbiArgs {
    let (mut xi, mut fi) = (0u8, 0u8);
    let mut out = AbiArgs::default();
    for (i, cs) in vals.iter().enumerate() {
        if call.sret && i == 0 {
            out.locs.push(alloc::vec![AbiLoc::Gpr(SRET_REG)]);
            continue;
        }
        let variadic = variadic(i);
        let ls = match cs[..] {
            [AbiClass::Int(_), AbiClass::Int(_)] => {
                let n = xi.next_multiple_of(2);
                if !variadic && n + 2 <= ARG_REGS {
                    xi = n + 2;
                    alloc::vec![AbiLoc::Gpr(n), AbiLoc::Gpr(n + 1)]
                } else {
                    if !variadic {
                        xi = ARG_REGS;
                    }
                    let at = out.push_stack(16, 16);
                    alloc::vec![AbiLoc::Stack(at), AbiLoc::Stack(at + 8)]
                }
            }
            _ => cs
                .iter()
                .map(|&c| match c {
                    AbiClass::Int(_) | AbiClass::Half if !variadic && xi < ARG_REGS => {
                        xi += 1;
                        AbiLoc::Gpr(xi - 1)
                    }
                    AbiClass::F32 | AbiClass::F64 | AbiClass::Vec(_) if !variadic && fi < ARG_REGS => {
                        fi += 1;
                        AbiLoc::Fpr(fi - 1)
                    }
                    _ => {
                        let size = if matches!(c, AbiClass::Vec(_)) { 16 } else { slot(c, variadic) };
                        AbiLoc::Stack(out.push_stack(size, size))
                    }
                })
                .collect(),
        };
        out.locs.push(ls);
    }
    out.gprs = xi;
    out
}

/// 返回值：整数依次 `x0`–`x7`，浮点与向量依次 `v0`–`v7`
pub(super) fn rets(vals: &[Vec<AbiClass>]) -> Option<Vec<Vec<AbiLoc>>> {
    let (mut xi, mut fi) = (0u8, 0u8);
    vals.iter()
        .map(|cs| {
            cs.iter()
                .map(|&c| match c {
                    AbiClass::Int(_) | AbiClass::Half if xi < ARG_REGS => {
                        xi += 1;
                        Some(AbiLoc::Gpr(xi - 1))
                    }
                    AbiClass::F32 | AbiClass::F64 | AbiClass::Vec(_) if fi < ARG_REGS => {
                        fi += 1;
                        Some(AbiLoc::Fpr(fi - 1))
                    }
                    _ => None,
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use AbiClass::{F32, Int};
    use AbiLoc::{Fpr, Gpr, Stack};

    #[test]
    fn pair_starts_even() {
        let vals = [alloc::vec![Int(32)], alloc::vec![Int(64), Int(64)], alloc::vec![F32]];
        let a = Aapcs64.args(&vals, AbiCall::default()).unwrap();
        assert_eq!(a.locs, [alloc::vec![Gpr(0)], alloc::vec![Gpr(2), Gpr(3)], alloc::vec![Fpr(0)]]);
        assert_eq!(a.gprs, 4);
    }

    #[test]
    fn sret_in_x8_and_slots_of_8() {
        let mut vals = alloc::vec![alloc::vec![Int(64)]];
        vals.extend((0..9).map(|_| alloc::vec![Int(8)]));
        let a = Aapcs64.args(&vals, AbiCall { sret: true, ..Default::default() }).unwrap();
        assert_eq!(a.locs[0], [Gpr(8)]);
        assert_eq!(a.locs[1], [Gpr(0)]);
        assert_eq!(a.locs[8], [Gpr(7)]);
        assert_eq!(a.locs[9], [Stack(0)]);
        assert_eq!(a.stack, 8);
    }
}
