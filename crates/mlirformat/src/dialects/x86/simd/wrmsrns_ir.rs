//! `x86.wrmsrns_ir`：`wrmsrns`（立即数、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `wrmsrns`
#[mlir::op(
    "x86.wrmsrns_ir",
    generic_only,
    mcfmt = "VEX.128.F3.MAP7.W0 F6 /0 id | EVEX.128.F3.MAP7.W0 F6 /0 id",
    asmfmt = "wrmsrns imm64, r64 | wrmsrns imm64, r64",
    op_en = "IM"
)]
#[derive(PartialEq)]
pub struct WrmsrnsIr {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
}

const ROLES: &[Role] = &[Role::Imm, Role::Use];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for WrmsrnsIr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.src1], imm: self.imm, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.wrmsrns_ir")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.wrmsrns_ir")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), imm: v.imm, enc: v.enc, ..Self::default() })
    }
}
