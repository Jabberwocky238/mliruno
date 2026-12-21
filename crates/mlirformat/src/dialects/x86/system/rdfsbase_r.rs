//! `x86.rdfsbase_r`：`rdfsbase`（寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `rdfsbase`
#[mlir::op(
    "x86.rdfsbase_r",
    generic_only,
    mcfmt = "F3 0F AE /0 | F3 REX.W 0F AE /0",
    asmfmt = "rdfsbase r32 | rdfsbase r64",
    op_en = "M"
)]
#[derive(PartialEq)]
pub struct RdfsbaseR {
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
}

const ROLES: &[Role] = &[Role::Def];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for RdfsbaseR {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.rdfsbase_r")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.rdfsbase_r")?;
        let mut t = v.defs.iter();
        Ok(Self { enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
