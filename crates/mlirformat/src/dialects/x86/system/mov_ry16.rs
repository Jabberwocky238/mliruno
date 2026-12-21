//! `x86.mov_ry16`：`mov`（寄存器、段寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `mov`
#[mlir::op(
    "x86.mov_ry16",
    generic_only,
    mcfmt = "8C /r",
    asmfmt = "mov r16, sreg",
    op_en = "MR"
)]
#[derive(PartialEq)]
pub struct MovRy16 {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 系统寄存器（段 / 控制 / 调试寄存器）的编号
    #[attr]
    pub sreg: u8,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
}

const ROLES: &[Role] = &[Role::Tied, Role::Sys(0)];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for MovRy16 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1], sreg: self.sreg, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.mov_ry16")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.mov_ry16")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), sreg: v.sreg, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
