use super::*;

/// `rdmsr`（寄存器、立即数）
#[mlir::op(
    "x86.rdmsr_ri",
    asmfmt = "rdmsr $dst:r64, $imm:imm64 \
        | rdmsr $dst:r64, $imm:imm64",
    mcfmt = "VEX.128.F2.MAP7.W0 F6 /0(dst) id(imm) \
        | EVEX.128.F2.MAP7.W0 F6 /0(dst) id(imm)"
)]
#[derive(PartialEq)]
pub struct RdmsrRi {
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
