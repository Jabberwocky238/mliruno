//! `x86.hreset_i`：`hreset`（立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `hreset`
#[mlir::op(
    "x86.hreset_i",
    generic_only,
    mcfmt = "F3 0F 3A F0 C0 ib",
    asmfmt = "hreset imm8",
    op_en = "I"
)]
#[derive(PartialEq)]
pub struct HresetI {
    /// 隐式读的 `eax`
    pub eax: ValueId,
    /// 立即数
    #[attr]
    pub imm: i64,
}

const ROLES: &[Role] = &[Role::Imm];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(32), 0)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for HresetI {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.eax], imm: self.imm, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.hreset_i")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.hreset_i")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { eax: u.next().unwrap_or_default(), imm: v.imm, ..Self::default() })
    }
}
