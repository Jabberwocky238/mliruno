//! `x86.sahf`：`sahf`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `sahf`
#[mlir::op(
    "x86.sahf",
    generic_only,
    mcfmt = "9E",
    asmfmt = "sahf ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Sahf {
    /// 隐式读的 `ax`
    pub ax: ValueId,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::R(16), 0)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Sahf {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], uses: vec![self.ax], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.sahf")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.sahf")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { ax: u.next().unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
