//! `aarch64.crc32cb`：CRC32CB（CRC-32C（Castagnoli），累加一个字节），`crc32cb <Wd>, <Wn>, <Wm>`；三个都是 32 位 `w`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// CRC32CB
#[mlir::op(
    "aarch64.crc32cb",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`crc32cb` $rd `,` $rn `,` $rm",
    mcfmt = "{rd.wide,rn.wide,rm.wide}:1 0 0 11010110 rm:5 010 1 00 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Crc32cb {
    /// 原 CRC 值 Wn
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 数据 Wm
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
        check_asm_mc::<Crc32cb>(&[("crc32cb w0, w1, w2", 0x1AC2_5020)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Crc32cb>(&["crc32cb w0, w1, x2"]);
    }
}
