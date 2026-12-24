//! `x86.cvtsi2sd_rr`：`cvtsi2sd`（寄存器、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Vreg;
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, OpWidth, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `cvtsi2sd`
#[mlir::op(
    "x86.cvtsi2sd_rr",
    generic_only,
    mcfmt = "w32: F2 0F 2A /r | w64: F2 REX.W 0F 2A /r",
    asmfmt = "cvtsi2sd xmm1, r32 | cvtsi2sd xmm1, r64",
    op_en = "RM"
)]
#[derive(PartialEq)]
pub struct Cvtsi2sdRr {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 第 2 个操作数（读）
    pub src2: ValueId,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 源（整数）的宽度，结果寄存器定不了；必须给，`None` 编码时报错（不按值的类型猜：64 位的源可能是零扩展出来的 32 位值）
    #[attr]
    pub width: Option<OpWidth>,
    /// 结果寄存器
    #[dtype]
    pub dst: Vreg,
}

const ROLES: &[Role] = &[Role::Tied, Role::Use];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Cvtsi2sdRr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let Some(width) = self.width else { return Err(PrintError::new("x86.cvtsi2sd_rr：没给操作宽度 width")) };
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1, self.src2], enc: self.enc, width: Some(width), group: width.bits(), ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.cvtsi2sd_rr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        const ROW_WIDTH: &[OpWidth] = &[OpWidth::W32, OpWidth::W64];
        let width = ROW_WIDTH.get(d.row).copied();
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.cvtsi2sd_rr")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), src2: u.next().unwrap_or_default(), enc: v.enc, width, dst: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
