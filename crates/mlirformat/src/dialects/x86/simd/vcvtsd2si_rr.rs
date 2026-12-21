//! `x86.vcvtsd2si_rr`：`vcvtsd2si`（寄存器、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Rc, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vcvtsd2si`
#[mlir::op(
    "x86.vcvtsd2si_rr",
    generic_only,
    mcfmt = "VEX.LIG.F2.0F.W1 2D /r | VEX.LIG.F2.0F.W0 2D /r | EVEX.LIG.F2.0F.W1 2D /r | EVEX.LIG.F2.0F.W0 2D /r",
    asmfmt = "vcvtsd2si r64, xmm2 | vcvtsd2si r32, xmm2 | vcvtsd2si r64, xmm2 {er} | vcvtsd2si r32, xmm2 {er}",
    op_en = "RM"
)]
#[derive(PartialEq)]
pub struct Vcvtsd2siRr {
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

impl<'a> SdmInsn<'a> for Vcvtsd2siRr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1], rc: self.rc, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vcvtsd2si_rr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vcvtsd2si_rr")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), rc: v.rc, enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
