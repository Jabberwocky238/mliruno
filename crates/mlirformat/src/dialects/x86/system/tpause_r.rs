//! `x86.tpause_r`：`tpause`（寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `tpause`
#[mlir::op(
    "x86.tpause_r",
    generic_only,
    mcfmt = "66 0F AE /6",
    asmfmt = "tpause r32",
    op_en = "M"
)]
#[derive(PartialEq)]
pub struct TpauseR {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 隐式读的 `eax`
    pub eax: ValueId,
    /// 隐式读的 `edx`
    pub edx: ValueId,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Use];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::R(32), 0), (Opnd::R(32), 2)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for TpauseR {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], uses: vec![self.src1, self.eax, self.edx], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.tpause_r")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.tpause_r")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), eax: u.next().unwrap_or_default(), edx: u.next().unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
