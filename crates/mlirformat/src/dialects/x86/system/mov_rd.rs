//! `x86.mov_rd`：`mov`（寄存器、调试寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `mov`
#[mlir::op(
    "x86.mov_rd",
    generic_only,
    mcfmt = "0F 21 /r N.E. | 0F 21 /r",
    asmfmt = "mov r32, dr | mov r64, dr",
    op_en = "MR"
)]
#[derive(PartialEq)]
pub struct MovRd {
    /// 系统寄存器（段 / 控制 / 调试寄存器）的编号
    #[attr]
    pub sreg: u8,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
}

const ROLES: &[Role] = &[Role::Def, Role::Sys(2)];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for MovRd {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], sreg: self.sreg, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.mov_rd")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.mov_rd")?;
        let mut t = v.defs.iter();
        Ok(Self { sreg: v.sreg, enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
