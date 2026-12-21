//! `x86.vcvttss2si_rr`：`vcvttss2si`（寄存器、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Rc, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vcvttss2si`
#[mlir::op(
    "x86.vcvttss2si_rr",
    generic_only,
    mcfmt = "VEX.LIG.F3.0F.W1 2C /r | VEX.LIG.F3.0F.W0 2C /r | EVEX.LIG.F3.0F.W1 2C /r | EVEX.LIG.F3.0F.W0 2C /r",
    asmfmt = "vcvttss2si r64, xmm2 | vcvttss2si r32, xmm2 | vcvttss2si r64, xmm2 {sae} | vcvttss2si r32, xmm2 {sae}",
    op_en = "RM"
)]
#[derive(PartialEq)]
pub struct Vcvttss2siRr {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 嵌入舍入 / `{sae}`
    #[attr]
    pub rc: Rc,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
}

const ROLES: &[Role] = &[Role::Def, Role::Use];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Vcvttss2siRr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1], rc: self.rc, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vcvttss2si_rr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vcvttss2si_rr")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), rc: v.rc, enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
