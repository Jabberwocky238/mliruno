//! `x86.crc32_rr`：`crc32`（寄存器、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `crc32`
#[mlir::op(
    "x86.crc32_rr",
    generic_only,
    mcfmt = "66 F2 0F 38 F1 /r o16 | F2 0F 38 F1 /r o32 | F2 0F 38 F0 /r | F2 REX.W 0F 38 F1 /r | F2 REX.W 0F 38 F0 /r | EVEX.128.66.MAP4.W0 F1 /r | EVEX.128.MAP4.W0 F1 /r | EVEX.128.MAP4.W0 F0 /r | EVEX.128.MAP4.W1 F1 /r | EVEX.128.MAP4.W1 F0 /r",
    asmfmt = "crc32 r32, r16 | crc32 r32, r32 | crc32 r32, r8 | crc32 r64, r64 | crc32 r64, r8 | crc32 r32, r16 | crc32 r32, r32 | crc32 r32, r8 | crc32 r64, r64 | crc32 r64, r8",
    op_en = "RM"
)]
#[derive(PartialEq)]
pub struct Crc32Rr {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 第 2 个操作数（读）
    pub src2: ValueId,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
}

const ROLES: &[Role] = &[Role::Tied, Role::Use];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Crc32Rr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1, self.src2], enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.crc32_rr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.crc32_rr")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), src2: u.next().unwrap_or_default(), enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
