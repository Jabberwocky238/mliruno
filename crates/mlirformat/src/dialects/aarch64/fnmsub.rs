//! `aarch64.fnmsub`：FNMSUB，`fnmsub <Rd>, <Rn>, <Rm>, <Ra>`（标量 h / s / d）。

use mlircontext::ValueId;

use super::reg::FloatReg;
use crate::mlir;

/// FNMSUB：浮点乘减取负 Rn*Rm - Ra
#[mlir::op(
    "aarch64.fnmsub",
    format = "$rn `,` $rm `,` $ra attr-dict `:` type($rn) `,` type($rm) `,` type($ra) `->` type($rd)",
    asmfmt = "`fnmsub` $rd `,` $rn `,` $rm `,` $ra",
    mcfmt = "00011111 {rd.size,rn.size,rm.size,ra.size}:2 1 rm:5 1 ra:5 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Fnmsub {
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
        check_asm_mc::<Fnmsub>(&[
            ("fnmsub h0, h1, h2, h3", 0x1FE2_8C20),
            ("fnmsub d0, d1, d2, d3", 0x1F62_8C20),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fnmsub>(&["fnmsub s0, s1, s2, d3", "fnmsub q0, q1, q2, q3", "fnmsub s0, s1, s2"]);
    }
}
