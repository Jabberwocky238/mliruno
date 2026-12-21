//! `x86.testui`：`testui`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use crate::dialects::x86::reg::{Eflags};
use crate::dialects::x86::sdm::{Args, Decoded, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `testui`
#[mlir::op(
    "x86.testui",
    generic_only,
    mcfmt = "F3 0F 01 ED",
    asmfmt = "testui ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Testui {
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Testui {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.testui")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.testui")?;
        Ok(Self { eflags: Eflags, ..Self::default() })
    }
}
