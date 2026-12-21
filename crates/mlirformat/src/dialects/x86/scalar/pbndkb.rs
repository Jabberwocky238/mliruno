//! `x86.pbndkb`：`pbndkb`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `pbndkb`
#[mlir::op(
    "x86.pbndkb",
    generic_only,
    mcfmt = "0F 01 C7",
    asmfmt = "pbndkb ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Pbndkb {
    /// 隐式读的 `rbx`
    pub rbx: ValueId,
    /// 隐式读的 `rcx`
    pub rcx: ValueId,
    /// 隐式写的 `rax`
    #[dtype]
    pub rax_out: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::R(64), 3), (Opnd::R(64), 1)], defs: &[(Opnd::R(64), 0)], kwb: false };

impl<'a> SdmInsn<'a> for Pbndkb {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.rax_out.to_type(), self.eflags.to_type()], uses: vec![self.rbx, self.rcx], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.pbndkb")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.pbndkb")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { rbx: u.next().unwrap_or_default(), rcx: u.next().unwrap_or_default(), rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
