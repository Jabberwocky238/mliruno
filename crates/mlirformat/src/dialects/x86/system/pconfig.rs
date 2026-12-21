//! `x86.pconfig`：`pconfig`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `pconfig`
#[mlir::op(
    "x86.pconfig",
    generic_only,
    mcfmt = "0F 01 C5",
    asmfmt = "pconfig ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Pconfig {
    /// 隐式读的 `rax`
    pub rax: ValueId,
    /// 隐式读的 `rbx`
    pub rbx: ValueId,
    /// 隐式读的 `rcx`
    pub rcx: ValueId,
    /// 隐式读的 `rdx`
    pub rdx: ValueId,
    /// 隐式写的 `rax`
    #[dtype]
    pub rax_out: Gpr,
    /// 隐式写的 `rbx`
    #[dtype]
    pub rbx_out: Gpr,
    /// 隐式写的 `rcx`
    #[dtype]
    pub rcx_out: Gpr,
    /// 隐式写的 `rdx`
    #[dtype]
    pub rdx_out: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::R(64), 0), (Opnd::R(64), 3), (Opnd::R(64), 1), (Opnd::R(64), 2)], defs: &[(Opnd::R(64), 0), (Opnd::R(64), 3), (Opnd::R(64), 1), (Opnd::R(64), 2)], kwb: false };

impl<'a> SdmInsn<'a> for Pconfig {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.rax_out.to_type(), self.rbx_out.to_type(), self.rcx_out.to_type(), self.rdx_out.to_type(), self.eflags.to_type()], uses: vec![self.rax, self.rbx, self.rcx, self.rdx], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.pconfig")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.pconfig")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { rax: u.next().unwrap_or_default(), rbx: u.next().unwrap_or_default(), rcx: u.next().unwrap_or_default(), rdx: u.next().unwrap_or_default(), rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rbx_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rcx_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rdx_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
