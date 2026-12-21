//! `aarch64.crc32x`：CRC32X（CRC-32，累加一个双字），`crc32x <Wd>, <Wn>, <Xm>`；数据 Rm 是 64 位 `x`，其余 `w`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// CRC32X
#[mlir::op(
    "aarch64.crc32x",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`crc32x` $rd `,` $rn `,` $rm",
    mcfmt = "{rm.wide}:1 0 0 11010110 rm:5 010 0 11 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Crc32x {
    /// 原 CRC 值 Wn
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 数据 Xm
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
    /// 结果 Wd 的寄存器
    #[dtype]
    pub rd: Gpr,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+crc -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Crc32x>(&[("crc32x w9, w10, x11", 0x9ACB_4D49)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Crc32x>(&["crc32x w0, w1"]);
    }
}
