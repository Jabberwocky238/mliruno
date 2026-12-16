//! `x86.out_if16`：`out`（立即数、写死的操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use super::super::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use super::super::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `out`
#[mlir::op(
    "x86.out_if16",
    generic_only,
    mcfmt = "66 E7 ib o16",
    asmfmt = "out imm8, <ax>",
    op_en = "IF"
)]
#[derive(PartialEq)]
pub struct OutIf16 {
    /// 隐式读的 `ax`
    pub ax: ValueId,
    /// 立即数
    #[attr]
    pub imm: i64,
}

const ROLES: &[Role] = &[Role::Imm, Role::Fixed];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(16), 0)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for OutIf16 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.ax], imm: self.imm, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.out_if16")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.out_if16")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { ax: u.next().unwrap_or_default(), imm: v.imm, ..Self::default() })
    }
}
