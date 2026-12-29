use super::*;

/// `adox`（寄存器、内存）
#[mlir::op(
    "x86.adox_rm",
    asmfmt = "adox $dst:r32, $addr:m32 \
        | adox $dst:r64, $addr:m64 \
        | adox $dst:r32, $addr:m32 \
        | adox $dst:r64, $addr:m64",
    mcfmt = "F3 0F 38 F6 /r({dst, src1}, addr) disp8*1 \
        | F3 REX.W 0F 38 F6 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.F3.MAP4.W0 66 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.F3.MAP4.W1 66 /r({dst, src1}, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AdoxRm {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
