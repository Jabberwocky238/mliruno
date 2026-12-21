//! `x86.clc`：`clc`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags};
use crate::dialects::x86::sdm::{Args, Decoded, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `clc`
#[mlir::op(
    "x86.clc",
    generic_only,
    mcfmt = "F8",
    asmfmt = "clc ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Clc {
    /// 读的条件标志
    pub flags: ValueId,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: true, write: true, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Clc {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], uses: vec![self.flags], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.clc")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.clc")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { flags: u.next().unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
