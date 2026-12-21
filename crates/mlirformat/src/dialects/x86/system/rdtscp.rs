//! `x86.rdtscp`：`rdtscp`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `rdtscp`
#[mlir::op(
    "x86.rdtscp",
    generic_only,
    mcfmt = "0F 01 F9",
    asmfmt = "rdtscp ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Rdtscp {
    /// 隐式写的 `rax`
    #[dtype]
    pub rax_out: Gpr,
    /// 隐式写的 `rcx`
    #[dtype]
    pub rcx_out: Gpr,
    /// 隐式写的 `rdx`
    #[dtype]
    pub rdx_out: Gpr,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[(Opnd::R(64), 0), (Opnd::R(64), 1), (Opnd::R(64), 2)], kwb: false };

impl<'a> SdmInsn<'a> for Rdtscp {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.rax_out.to_type(), self.rcx_out.to_type(), self.rdx_out.to_type()], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.rdtscp")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.rdtscp")?;
        let mut t = v.defs.iter();
        Ok(Self { rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rcx_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rdx_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
