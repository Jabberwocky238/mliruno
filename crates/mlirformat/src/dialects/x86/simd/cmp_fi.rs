//! `x86.cmp_fi`：`cmp`（写死的操作数、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use super::super::reg::{Eflags};
use super::super::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use super::super::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `cmp`
#[mlir::op(
    "x86.cmp_fi",
    generic_only,
    mcfmt = "3C ib",
    asmfmt = "cmp <al>, imm8",
    op_en = "FI"
)]
#[derive(PartialEq)]
pub struct CmpFi {
    /// 隐式读的 `al`
    pub al: ValueId,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Fixed, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::R(8), 0)], defs: &[] };

impl<'a> SdmInsn<'a> for CmpFi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], uses: vec![self.al], imm: self.imm, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.cmp_fi")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(Self::SDM, ROLES, FLAGS, d, ssa, p, "x86.cmp_fi")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { al: u.next().unwrap_or_default(), imm: v.imm, eflags: Eflags, ..Self::default() })
    }
}
