//! `x86.movabs_ri`：`movabs`（寄存器、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `movabs`
#[mlir::op(
    "x86.movabs_ri",
    generic_only,
    mcfmt = "REX.W B8+rd io",
    asmfmt = "movabs r64, imm64",
    op_en = "OI"
)]
#[derive(PartialEq)]
pub struct MovabsRi {
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
}

const ROLES: &[Role] = &[Role::Def, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for MovabsRi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], imm: self.imm, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.movabs_ri")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.movabs_ri")?;
        let mut t = v.defs.iter();
        Ok(Self { imm: v.imm, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
