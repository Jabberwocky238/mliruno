//! `aarch64.udf`：UDF（永久未定义），`udf #imm16`。

use crate::mlir;

/// UDF
#[mlir::op(
    "aarch64.udf",
    format = "$imm attr-dict",
    asmfmt = "`udf` `#` $imm",
    mcfmt = "0000000000000000 imm:16",
    traits(VolatileWrite)
)]
#[derive(PartialEq)]
pub struct Udf {
    /// 16 位立即数
    pub imm: u16,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Udf>(&[
            ("udf #1", 0x0000_0001),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Udf>(&["udf #65536"]);
    }
}
