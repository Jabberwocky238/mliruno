//! Apple arm64

use alloc::vec::Vec;

use mlircontext::{ABI, AbiArgs, AbiCall, AbiClass, AbiLoc};

use super::aapcs64;

/// Apple arm64（macOS / iOS）：同 [`Aapcs64`](super::Aapcs64)，不同处：栈上的实参按自身大小对齐、紧挨着放（不是每个
/// 8 字节）；变参一律放栈上（每个 8 字节，两倍宽的整数 16 字节）；带 `zeroext` / `signext` 的窄整数实参 / 返回值由
/// 调用方 / 被调方扩展到 32 位（[`ABI::EXTENDS_NARROW`]）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DarwinArm64;

/// 不是向量的部分在栈上紧挨着放时占的字节数（按它对齐）
fn stack_size(c: AbiClass) -> i64 {
    match c {
        AbiClass::Int(w) => i64::from(w.div_ceil(8).next_power_of_two().min(8)),
        AbiClass::Half => 2,
        AbiClass::F32 => 4,
        AbiClass::F64 => 8,
        AbiClass::Vec(_) => 16,
    }
}

impl ABI for DarwinArm64 {
    const GPR_ARGS: u8 = 8;
    const EXTENDS_NARROW: bool = true;

    fn gpr_arg(self, i: u8) -> u8 {
        i
    }

    fn args(self, vals: &[Vec<AbiClass>], call: AbiCall) -> Option<AbiArgs> {
        let variadic = |i: usize| call.fixed.is_some_and(|n| i >= n);
        Some(aapcs64::assign(vals, call, variadic, |c, v| if v { 8 } else { stack_size(c) }))
    }

    fn rets(self, vals: &[Vec<AbiClass>]) -> Option<Vec<Vec<AbiLoc>>> {
        aapcs64::rets(vals)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use AbiClass::Int;
    use AbiLoc::{Gpr, Stack};

    #[test]
    fn packed_stack_and_variadic_on_stack() {
        let mut vals: Vec<_> = (0..8).map(|_| alloc::vec![Int(64)]).collect();
        vals.push(alloc::vec![Int(8)]);
        vals.push(alloc::vec![Int(32)]);
        let a = DarwinArm64.args(&vals, AbiCall::default()).unwrap();
        assert_eq!((a.locs[8][0], a.locs[9][0]), (Stack(0), Stack(4)));
        let v = DarwinArm64.args(&[alloc::vec![Int(64)], alloc::vec![Int(32)]], AbiCall { fixed: Some(1), sret: false }).unwrap();
        assert_eq!(v.locs, [alloc::vec![Gpr(0)], alloc::vec![Stack(0)]]);
    }
}
