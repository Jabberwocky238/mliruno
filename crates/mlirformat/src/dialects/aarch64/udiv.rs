//! `aarch64.udiv`：UDIV（无符号除法），`udiv <Rd>, <Rn>, <Rm>`；三个寄存器编号 31 都是零寄存器。
//!
//! ```text
//! 31 30 29 28      21 20  16 15    10 9   5 4   0
//! sf  0  0  11010110    Rm   000010    Rn    Rd
//! ```

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// UDIV：无符号除法
#[mlir::op(
    "aarch64.udiv",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`udiv` $rd `,` $rn `,` $rm",
    mcfmt = "{rd.wide,rn.wide,rm.wide}:1 0011010110 rm:5 000010 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Udiv {
    /// 操作数 Rn
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 操作数 Rm
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
    /// 结果 Rd 的寄存器
    #[dtype]
    pub rd: Gpr,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Udiv>(&[("udiv x0, x1, x2", 0x9AC2_0820)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Udiv>(&["udiv x0, x1, w2", "udiv x0, x1"]);
    }
}
