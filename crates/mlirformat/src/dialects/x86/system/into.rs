//! `x86.into`：`into`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::sdm::{Args, Decoded, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `into`
#[mlir::op(
    "x86.into",
    generic_only,
    mcfmt = "CE N.E.",
    asmfmt = "into ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Into {
    /// 读的条件标志
    pub flags: ValueId,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: true, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Into {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.flags], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.into")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.into")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { flags: u.next().unwrap_or_default(), ..Self::default() })
    }
}
