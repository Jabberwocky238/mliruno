//! `x86.call_r16`：`call`（寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use super::super::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use super::super::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `call`
#[mlir::op(
    "x86.call_r16",
    generic_only,
    mcfmt = "66 FF /2 o16 N.E.",
    asmfmt = "call r16",
    op_en = "M"
)]
#[derive(PartialEq)]
pub struct CallR16 {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 隐式读的 `esp`
    pub esp: ValueId,
}

const ROLES: &[Role] = &[Role::Use];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(32), 4)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for CallR16 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.src1, self.esp], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.call_r16")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(Self::SDM, ROLES, FLAGS, d, ssa, p, "x86.call_r16")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), esp: u.next().unwrap_or_default(), ..Self::default() })
    }
}
