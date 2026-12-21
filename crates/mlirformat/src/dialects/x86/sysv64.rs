//! SysV x86-64

use alloc::vec::Vec;

use mlircontext::{ABI, AbiArgs, AbiCall, AbiClass, AbiLoc};

/// SysV x86-64（Linux 等）：整数 / 指针实参依次放 `rdi` `rsi` `rdx` `rcx` `r8` `r9`，浮点与向量放 `xmm0`–`xmm7`，用完的依次
/// 放栈上（每个 8 字节，向量 16 字节、按 16 字节对齐）；两倍宽的整数占两个相继的整数寄存器，放不下时整个上栈、按 16 字节
/// 对齐。`sret` 的地址就是第一个整数实参。返回值依次放 `rax` `rdx` `rcx` `r8`、`xmm0`–`xmm3`（同 LLVM 的
/// `RetCC_X86Common`：超出 SysV 的两个只在直接返回多个值时用到）。变参调用在 `al` 里放用到的向量寄存器个数（调用方的事）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SysV64;

/// 整数参数寄存器：rdi rsi rdx rcx r8 r9
const ARG_X: [u8; 6] = [7, 6, 2, 1, 8, 9];
/// 浮点参数寄存器个数（xmm0–xmm7）
const ARG_F: u8 = 8;
/// 整数 / 浮点返回值寄存器：rax rdx rcx r8、xmm0–xmm3
const RET_X: [u8; 4] = [0, 2, 1, 8];
const RET_F: [u8; 4] = [0, 1, 2, 3];

impl ABI for SysV64 {
    const GPR_ARGS: u8 = ARG_X.len() as u8;

    fn gpr_arg(self, i: u8) -> u8 {
        ARG_X[usize::from(i)]
    }

    fn args(self, vals: &[Vec<AbiClass>], _: AbiCall) -> Option<AbiArgs> {
        let (mut xi, mut fi) = (0usize, 0u8);
        let mut out = AbiArgs::default();
        for cs in vals {
            let ls = match cs[..] {
                [AbiClass::Int(_), AbiClass::Int(_)] => {
                    if xi + 2 <= ARG_X.len() {
                        xi += 2;
                        alloc::vec![AbiLoc::Gpr(ARG_X[xi - 2]), AbiLoc::Gpr(ARG_X[xi - 1])]
                    } else {
                        let at = out.push_stack(16, 16);
                        alloc::vec![AbiLoc::Stack(at), AbiLoc::Stack(at + 8)]
                    }
                }
                _ => cs
                    .iter()
                    .map(|&c| match c {
                        AbiClass::Int(_) | AbiClass::Half if xi < ARG_X.len() => {
                            xi += 1;
                            AbiLoc::Gpr(ARG_X[xi - 1])
                        }
                        AbiClass::F32 | AbiClass::F64 | AbiClass::Vec(_) if fi < ARG_F => {
                            fi += 1;
                            AbiLoc::Fpr(fi - 1)
                        }
                        AbiClass::Vec(_) => AbiLoc::Stack(out.push_stack(16, 16)),
                        _ => AbiLoc::Stack(out.push_stack(8, 8)),
                    })
                    .collect(),
            };
            out.locs.push(ls);
        }
        out.gprs = xi as u8;
        Some(out)
    }

    fn rets(self, vals: &[Vec<AbiClass>]) -> Option<Vec<Vec<AbiLoc>>> {
        let (mut xi, mut fi) = (0usize, 0usize);
        vals.iter()
            .map(|cs| {
                cs.iter()
                    .map(|&c| match c {
                        AbiClass::Int(_) | AbiClass::Half if xi < RET_X.len() => {
                            xi += 1;
                            Some(AbiLoc::Gpr(RET_X[xi - 1]))
                        }
                        AbiClass::F32 | AbiClass::F64 | AbiClass::Vec(_) if fi < RET_F.len() => {
                            fi += 1;
                            Some(AbiLoc::Fpr(RET_F[fi - 1]))
                        }
                        _ => None,
                    })
                    .collect()
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use AbiClass::{F64, Int};
    use AbiLoc::{Fpr, Gpr, Stack};

    #[test]
    fn ints_then_stack() {
        let vals: Vec<_> = (0..8).map(|_| alloc::vec![Int(64)]).collect();
        let a = SysV64.args(&vals, AbiCall::default()).unwrap();
        let flat: Vec<_> = a.locs.iter().map(|l| l[0]).collect();
        assert_eq!(flat, [Gpr(7), Gpr(6), Gpr(2), Gpr(1), Gpr(8), Gpr(9), Stack(0), Stack(8)]);
        assert_eq!((a.gprs, a.stack), (6, 16));
    }

    #[test]
    fn pair_goes_to_stack_whole() {
        let mut vals: Vec<_> = (0..5).map(|_| alloc::vec![Int(64)]).collect();
        vals.push(alloc::vec![Int(64), Int(64)]);
        vals.push(alloc::vec![F64]);
        let a = SysV64.args(&vals, AbiCall::default()).unwrap();
        assert_eq!(a.locs[5], [Stack(0), Stack(8)]);
        assert_eq!(a.locs[6], [Fpr(0)]);
    }

    #[test]
    fn rets_use_four_regs() {
        let vals = [alloc::vec![Int(64), Int(64)], alloc::vec![Int(64), Int(64)]];
        assert_eq!(SysV64.rets(&vals).unwrap(), [[Gpr(0), Gpr(2)], [Gpr(1), Gpr(8)]]);
        assert!(SysV64.rets(&alloc::vec![alloc::vec![Int(8)]; 5]).is_none());
    }
}
