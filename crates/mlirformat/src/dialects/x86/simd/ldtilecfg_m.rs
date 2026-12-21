//! `x86.ldtilecfg_m`：`ldtilecfg`（内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Tmm;
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `ldtilecfg`
#[mlir::op(
    "x86.ldtilecfg_m",
    generic_only,
    mcfmt = "VEX.128.0F38.W0 49 /0 | EVEX.128.0F38.W0 49 /0",
    asmfmt = "ldtilecfg m | ldtilecfg m",
    op_en = "M",
    disp8n = "1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LdtilecfgM {
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 隐式写的 `tmm0`
    #[dtype]
    pub tmm0_out: Tmm,
    /// 隐式写的 `tmm1`
    #[dtype]
    pub tmm1_out: Tmm,
    /// 隐式写的 `tmm2`
    #[dtype]
    pub tmm2_out: Tmm,
    /// 隐式写的 `tmm3`
    #[dtype]
    pub tmm3_out: Tmm,
    /// 隐式写的 `tmm4`
    #[dtype]
    pub tmm4_out: Tmm,
    /// 隐式写的 `tmm5`
    #[dtype]
    pub tmm5_out: Tmm,
    /// 隐式写的 `tmm6`
    #[dtype]
    pub tmm6_out: Tmm,
    /// 隐式写的 `tmm7`
    #[dtype]
    pub tmm7_out: Tmm,
}

const ROLES: &[Role] = &[Role::Mem];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[(Opnd::T, 0), (Opnd::T, 1), (Opnd::T, 2), (Opnd::T, 3), (Opnd::T, 4), (Opnd::T, 5), (Opnd::T, 6), (Opnd::T, 7)], kwb: false };

impl<'a> SdmInsn<'a> for LdtilecfgM {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.tmm0_out.to_type(), self.tmm1_out.to_type(), self.tmm2_out.to_type(), self.tmm3_out.to_type(), self.tmm4_out.to_type(), self.tmm5_out.to_type(), self.tmm6_out.to_type(), self.tmm7_out.to_type()], mem: Mem::of(self.base, self.index, &self.addr), enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.ldtilecfg_m")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.ldtilecfg_m")?;
        let mut t = v.defs.iter();
        Ok(Self { base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, tmm0_out: t.next().and_then(|x| Tmm::from_type(x).ok()).unwrap_or_default(), tmm1_out: t.next().and_then(|x| Tmm::from_type(x).ok()).unwrap_or_default(), tmm2_out: t.next().and_then(|x| Tmm::from_type(x).ok()).unwrap_or_default(), tmm3_out: t.next().and_then(|x| Tmm::from_type(x).ok()).unwrap_or_default(), tmm4_out: t.next().and_then(|x| Tmm::from_type(x).ok()).unwrap_or_default(), tmm5_out: t.next().and_then(|x| Tmm::from_type(x).ok()).unwrap_or_default(), tmm6_out: t.next().and_then(|x| Tmm::from_type(x).ok()).unwrap_or_default(), tmm7_out: t.next().and_then(|x| Tmm::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
