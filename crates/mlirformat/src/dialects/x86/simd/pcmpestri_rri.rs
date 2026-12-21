//! `x86.pcmpestri_rri`：`pcmpestri`（寄存器、寄存器、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `pcmpestri`
#[mlir::op(
    "x86.pcmpestri_rri",
    generic_only,
    mcfmt = "66 0F 3A 61 /r ib",
    asmfmt = "pcmpestri xmm1, xmm2, imm8",
    op_en = "RMI"
)]
#[derive(PartialEq)]
pub struct PcmpestriRri {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 第 2 个操作数（读）
    pub src2: ValueId,
    /// 隐式读的 `eax`
    pub eax: ValueId,
    /// 隐式读的 `edx`
    pub edx: ValueId,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 隐式写的 `ecx`
    #[dtype]
    pub ecx_out: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Use, Role::Use, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::R(32), 0), (Opnd::R(32), 2)], defs: &[(Opnd::R(32), 1)], kwb: false };

impl<'a> SdmInsn<'a> for PcmpestriRri {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.ecx_out.to_type(), self.eflags.to_type()], uses: vec![self.src1, self.src2, self.eax, self.edx], imm: self.imm, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.pcmpestri_rri")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.pcmpestri_rri")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), src2: u.next().unwrap_or_default(), eax: u.next().unwrap_or_default(), edx: u.next().unwrap_or_default(), imm: v.imm, ecx_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
