//! `x86.mov_ry64`：`mov`（寄存器、段寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `mov`
#[mlir::op(
    "x86.mov_ry64",
    generic_only,
    mcfmt = "REX.W 8C /r",
    asmfmt = "mov r64, sreg",
    op_en = "MR"
)]
#[derive(PartialEq)]
pub struct MovRy64 {
    /// 系统寄存器（段 / 控制 / 调试寄存器）的编号
    #[attr]
    pub sreg: u8,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
}

const ROLES: &[Role] = &[Role::Def, Role::Sys(0)];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for MovRy64 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], sreg: self.sreg, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.mov_ry64")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.mov_ry64")?;
        let mut t = v.defs.iter();
        Ok(Self { sreg: v.sreg, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
