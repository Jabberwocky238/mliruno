//! `x86.wrmsrlist`：`wrmsrlist`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `wrmsrlist`
#[mlir::op(
    "x86.wrmsrlist",
    generic_only,
    mcfmt = "F3 0F 01 C6",
    asmfmt = "wrmsrlist ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Wrmsrlist {
    /// 隐式读的 `rsi`
    pub rsi: ValueId,
    /// 隐式读的 `rdi`
    pub rdi: ValueId,
    /// 隐式读的 `rcx`
    pub rcx: ValueId,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(64), 6), (Opnd::R(64), 7), (Opnd::R(64), 1)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Wrmsrlist {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.rsi, self.rdi, self.rcx], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.wrmsrlist")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.wrmsrlist")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { rsi: u.next().unwrap_or_default(), rdi: u.next().unwrap_or_default(), rcx: u.next().unwrap_or_default(), ..Self::default() })
    }
}
