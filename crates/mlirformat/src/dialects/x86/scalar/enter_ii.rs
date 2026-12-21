//! `x86.enter_ii`：`enter`（立即数、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use crate::dialects::x86::sdm::{Args, Decoded, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `enter`
#[mlir::op(
    "x86.enter_ii",
    generic_only,
    mcfmt = "C8 iw ib",
    asmfmt = "enter imm16, imm8",
    op_en = "IJ"
)]
#[derive(PartialEq)]
pub struct EnterIi {
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 第二个立即数
    #[attr]
    pub imm2: i64,
}

const ROLES: &[Role] = &[Role::Imm, Role::Imm2];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for EnterIi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { imm: self.imm, imm2: self.imm2, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.enter_ii")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.enter_ii")?;
        Ok(Self { imm: v.imm, imm2: v.imm2, ..Self::default() })
    }
}
