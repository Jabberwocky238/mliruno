//! `x86.in_fi8`：`in`（写死的操作数、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use super::super::reg::{Gpr};
use super::super::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use super::super::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `in`
#[mlir::op(
    "x86.in_fi8",
    generic_only,
    mcfmt = "E4 ib",
    asmfmt = "in <al>, imm8",
    op_en = "FI"
)]
#[derive(PartialEq)]
pub struct InFi8 {
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 隐式写的 `al`
    #[dtype]
    pub al_out: Gpr,
}

const ROLES: &[Role] = &[Role::Fixed, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[(Opnd::R(8), 0)], kwb: false };

impl<'a> SdmInsn<'a> for InFi8 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.al_out.to_type()], imm: self.imm, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.in_fi8")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.in_fi8")?;
        let mut t = v.defs.iter();
        Ok(Self { imm: v.imm, al_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
