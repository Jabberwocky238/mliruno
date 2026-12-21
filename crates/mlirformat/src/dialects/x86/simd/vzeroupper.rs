//! `x86.vzeroupper`：`vzeroupper`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use crate::dialects::x86::vreg::Vreg;
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vzeroupper`
#[mlir::op(
    "x86.vzeroupper",
    generic_only,
    mcfmt = "VEX.128.0F.WIG 77",
    asmfmt = "vzeroupper ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Vzeroupper {
    /// 隐式写的 `ymm0`
    #[dtype]
    pub ymm0_out: Vreg,
    /// 隐式写的 `ymm1`
    #[dtype]
    pub ymm1_out: Vreg,
    /// 隐式写的 `ymm2`
    #[dtype]
    pub ymm2_out: Vreg,
    /// 隐式写的 `ymm3`
    #[dtype]
    pub ymm3_out: Vreg,
    /// 隐式写的 `ymm4`
    #[dtype]
    pub ymm4_out: Vreg,
    /// 隐式写的 `ymm5`
    #[dtype]
    pub ymm5_out: Vreg,
    /// 隐式写的 `ymm6`
    #[dtype]
    pub ymm6_out: Vreg,
    /// 隐式写的 `ymm7`
    #[dtype]
    pub ymm7_out: Vreg,
    /// 隐式写的 `ymm8`
    #[dtype]
    pub ymm8_out: Vreg,
    /// 隐式写的 `ymm9`
    #[dtype]
    pub ymm9_out: Vreg,
    /// 隐式写的 `ymm10`
    #[dtype]
    pub ymm10_out: Vreg,
    /// 隐式写的 `ymm11`
    #[dtype]
    pub ymm11_out: Vreg,
    /// 隐式写的 `ymm12`
    #[dtype]
    pub ymm12_out: Vreg,
    /// 隐式写的 `ymm13`
    #[dtype]
    pub ymm13_out: Vreg,
    /// 隐式写的 `ymm14`
    #[dtype]
    pub ymm14_out: Vreg,
    /// 隐式写的 `ymm15`
    #[dtype]
    pub ymm15_out: Vreg,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[(Opnd::V(1), 0), (Opnd::V(1), 1), (Opnd::V(1), 2), (Opnd::V(1), 3), (Opnd::V(1), 4), (Opnd::V(1), 5), (Opnd::V(1), 6), (Opnd::V(1), 7), (Opnd::V(1), 8), (Opnd::V(1), 9), (Opnd::V(1), 10), (Opnd::V(1), 11), (Opnd::V(1), 12), (Opnd::V(1), 13), (Opnd::V(1), 14), (Opnd::V(1), 15)], kwb: false };

impl<'a> SdmInsn<'a> for Vzeroupper {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.ymm0_out.to_type(), self.ymm1_out.to_type(), self.ymm2_out.to_type(), self.ymm3_out.to_type(), self.ymm4_out.to_type(), self.ymm5_out.to_type(), self.ymm6_out.to_type(), self.ymm7_out.to_type(), self.ymm8_out.to_type(), self.ymm9_out.to_type(), self.ymm10_out.to_type(), self.ymm11_out.to_type(), self.ymm12_out.to_type(), self.ymm13_out.to_type(), self.ymm14_out.to_type(), self.ymm15_out.to_type()], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vzeroupper")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vzeroupper")?;
        let mut t = v.defs.iter();
        Ok(Self { ymm0_out: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ymm1_out: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ymm2_out: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ymm3_out: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ymm4_out: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ymm5_out: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ymm6_out: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ymm7_out: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ymm8_out: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ymm9_out: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ymm10_out: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ymm11_out: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ymm12_out: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ymm13_out: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ymm14_out: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ymm15_out: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
