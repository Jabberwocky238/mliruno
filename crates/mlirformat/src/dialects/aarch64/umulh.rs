//! `aarch64.umulh`：UMULH（无符号乘取高位），`umulh <Rd>, <Rn>, <Rm>`。

use mlircontext::ValueId;

use super::reg::GprX;
use crate::mlir;

/// UMULH：无符号乘取高位
#[mlir::op(
    "aarch64.umulh",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`umulh` $rd `,` $rn `,` $rm",
    mcfmt = "1 0011011 110 rm:5 0 11111 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Umulh {
    /// 被乘数 Rn
    #[dtype(reg = GprX)]
    pub rn: ValueId,
    /// 乘数 Rm
    #[dtype(reg = GprX)]
    pub rm: ValueId,
    /// 结果 Rd 的寄存器（只有 X）
    #[dtype]
    pub rd: GprX,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Umulh>(&[("umulh x17, x18, x19", 0x9BD3_7E51)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Umulh>(&["umulh x0, w1, w2"]);
    }
}
