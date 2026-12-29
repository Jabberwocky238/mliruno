use super::*;

/// `adox`（寄存器、寄存器）
#[mlir::op(
    "x86.adox_rr",
    asmfmt = "adox $dst:r32, $src2:r32 \
        | adox $dst:r64, $src2:r64 \
        | adox $dst:r32, $src2:r32 \
        | adox $dst:r64, $src2:r64",
    mcfmt = "F3 0F 38 F6 /r({dst, src1}, src2) \
        | F3 REX.W 0F 38 F6 /r({dst, src1}, src2) \
        | EVEX.128.F3.MAP4.W0 66 /r({dst, src1}, src2) \
        | EVEX.128.F3.MAP4.W1 66 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AdoxRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
