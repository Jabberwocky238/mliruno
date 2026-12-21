//! `aarch64.fnmadd`：FNMADD，`fnmadd <Rd>, <Rn>, <Rm>, <Ra>`（标量 h / s / d）。

use mlircontext::ValueId;

use super::reg::FloatReg;
use crate::mlir;

/// FNMADD：浮点乘加取负 -(Ra + Rn*Rm)
#[mlir::op(
    "aarch64.fnmadd",
    format = "$rn `,` $rm `,` $ra attr-dict `:` type($rn) `,` type($rm) `,` type($ra) `->` type($rd)",
    asmfmt = "`fnmadd` $rd `,` $rn `,` $rm `,` $ra",
    mcfmt = "00011111 {rd.size,rn.size,rm.size,ra.size}:2 1 rm:5 0 ra:5 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Fnmadd {
    /// 源 Rn
    #[dtype(reg = FloatReg)]
    pub rn: ValueId,
    /// 源 Rm
    #[dtype(reg = FloatReg)]
    pub rm: ValueId,
    /// 源 Ra（加数）
    #[dtype(reg = FloatReg)]
    pub ra: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d）
    #[dtype]
    pub rd: FloatReg,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Fnmadd>(&[
            ("fnmadd d0, d1, d2, d3", 0x1F62_0C20),
            ("fnmadd s0, s1, s2, s3", 0x1F22_0C20),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fnmadd>(&["fnmadd s0, s1, s2, d3", "fnmadd q0, q1, q2, q3", "fnmadd s0, s1, s2"]);
    }
}
