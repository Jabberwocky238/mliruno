//! `x86.rol_nf_rf`：`rol`（寄存器、写死的操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `rol`
#[mlir::op(
    "x86.rol_nf_rf",
    generic_only,
    mcfmt = "EVEX.128.66.MAP4.W0.NF D3 /0 | EVEX.128.MAP4.W0.NF D3 /0 | EVEX.128.MAP4.W1.NF D3 /0 | EVEX.128.MAP4.W0.NF D2 /0",
    asmfmt = "{nf} rol r16, <cl> | {nf} rol r32, <cl> | {nf} rol r64, <cl> | {nf} rol r8, <cl>",
    op_en = "MF"
)]
#[derive(PartialEq)]
pub struct RolNfRf {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 隐式读的 `cl`
    pub cl: ValueId,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
}

const ROLES: &[Role] = &[Role::Tied, Role::Fixed];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(8), 1)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for RolNfRf {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1, self.cl], enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.rol_nf_rf")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.rol_nf_rf")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), cl: u.next().unwrap_or_default(), enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
