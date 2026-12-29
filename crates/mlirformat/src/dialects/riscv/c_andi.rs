//! `riscv.c_andi`：C.ANDI（C 扩展），`c.andi a0, 7`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::cimm::CImm;
use super::regin::GprC;
use crate::mlir;

/// C.ANDI：与立即数，`andi rd', rd', imm`
#[mlir::op(
    "riscv.c_andi",
    format = "$rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`c.andi` $rd `,` $imm",
    mcfmt = "100 imm[5] 10 {rd, rs1}:3 imm[4:0] 01",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CAndi {
    /// 源寄存器 rs1
    #[dtype(reg = GprC)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: GprC,
    /// 立即数
    pub imm: CImm<-32, 31>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CAndi>(&[("c.andi a0, 7", &[0x1D, 0x89])]);
    }
}
