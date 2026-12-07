//! `x86.sysenter`：`sysenter`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use super::super::sdm::{Args, Decoded, SdmInsn, Track};
use super::super::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `sysenter`
#[mlir::op(
    "x86.sysenter",
    generic_only,
    mcfmt = "0F 34",
    asmfmt = "sysenter ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Sysenter {
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[] };

impl<'a> SdmInsn<'a> for Sysenter {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals::default();
        args(ROLES, FLAGS, &v, ssa, "x86.sysenter")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(Self::SDM, ROLES, FLAGS, d, ssa, p, "x86.sysenter")?;
        drop(v);
        Ok(Self::default())
    }
}
