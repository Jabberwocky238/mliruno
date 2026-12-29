use super::*;

/// `urdmsr`（寄存器、立即数）
#[mlir::op(
    "x86.urdmsr_ri",
    asmfmt = "urdmsr $dst:r64, $imm:imm64 \
        | urdmsr $dst:r64, $imm:imm64",
    mcfmt = "VEX.128.F2.MAP7.W0 F8 /0(dst) id(imm) \
        | EVEX.128.F2.MAP7.W0 F8 /0(dst) id(imm)"
)]
#[derive(PartialEq)]
pub struct UrdmsrRi {
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
