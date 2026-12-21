//! `x86.mov_yr`：`mov`（段寄存器、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `mov`
#[mlir::op(
    "x86.mov_yr",
    generic_only,
    mcfmt = "66 8E /r o16 | 8E /r o32 | REX.W 8E /r",
    asmfmt = "mov sreg, r16 | mov sreg, r32 | mov sreg, r64",
    op_en = "RM"
)]
#[derive(PartialEq)]
pub struct MovYr {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 系统寄存器（段 / 控制 / 调试寄存器）的编号
    #[attr]
    pub sreg: u8,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
}

const ROLES: &[Role] = &[Role::Sys(0), Role::Use];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for MovYr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.src1], sreg: self.sreg, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.mov_yr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.mov_yr")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), sreg: v.sreg, enc: v.enc, ..Self::default() })
    }
}
