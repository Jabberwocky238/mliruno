//! `x86.saveprevssp`：`saveprevssp`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use crate::dialects::x86::sdm::{Args, Decoded, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `saveprevssp`
#[mlir::op(
    "x86.saveprevssp",
    generic_only,
    mcfmt = "F3 0F 01 EA",
    asmfmt = "saveprevssp ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Saveprevssp {
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Saveprevssp {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals::default();
        args(ROLES, FLAGS, &v, ssa, "x86.saveprevssp")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.saveprevssp")?;
        Ok(Self::default())
    }
}
