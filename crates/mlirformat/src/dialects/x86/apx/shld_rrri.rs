//! `x86.shld_rrri`：`shld`（寄存器、寄存器、寄存器、立即数；16 / 32 / 64 位）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::format;
use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, OpWidth, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `shld`
#[mlir::op(
    "x86.shld_rrri",
    generic_only,
    mcfmt = "w16: EVEX.128.66.MAP4.W0.ND 24 /r ib | w32: EVEX.128.MAP4.W0.ND 24 /r ib | w64: EVEX.128.MAP4.W1.ND 24 /r ib",
    asmfmt = "shld r16, r16, r16, imm8 | shld r32, r32, r32, imm8 | shld r64, r64, r64, imm8",
    op_en = "VMRI"
)]
#[derive(PartialEq)]
pub struct ShldRrri {
    /// 第 1 个操作数（读；只在部分写的宽度读旧值）
    pub src1: Option<ValueId>,
    /// 第 2 个操作数（读）
    pub src2: ValueId,
    /// 第 3 个操作数（读）
    pub src3: ValueId,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 操作宽度（16 / 32 / 64 位）
    #[attr]
    pub width: OpWidth,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

/// 各宽度的角色与隐式读写
fn spec(w: OpWidth) -> Option<(&'static [Role], Flags)> {
    match w {
        OpWidth::W16 => Some((&[Role::Tied, Role::Use, Role::Use, Role::Imm], Flags { read: false, write: true, uses: &[], defs: &[], kwb: false })),
        OpWidth::W32 => Some((&[Role::Def, Role::Use, Role::Use, Role::Imm], Flags { read: false, write: true, uses: &[], defs: &[], kwb: false })),
        OpWidth::W64 => Some((&[Role::Def, Role::Use, Role::Use, Role::Imm], Flags { read: false, write: true, uses: &[], defs: &[], kwb: false })),
        _ => None,
    }
}

/// 各行（`mcfmt` 的次序）的宽度
const ROW_WIDTH: &[OpWidth] = &[OpWidth::W16, OpWidth::W32, OpWidth::W64];

impl<'a> SdmInsn<'a> for ShldRrri {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let Some((roles, flags)) = spec(self.width) else { return Err(PrintError::new(format!("x86.shld_rrri：没有 {} 位的形式", self.width.bits()))) };
        let (defs, uses) = match self.width {
            OpWidth::W16 => (vec![self.dst.to_type(), self.eflags.to_type()], vec![self.src1.unwrap_or_default(), self.src2, self.src3]),
            OpWidth::W32 => (vec![self.dst.to_type(), self.eflags.to_type()], vec![self.src2, self.src3]),
            OpWidth::W64 => (vec![self.dst.to_type(), self.eflags.to_type()], vec![self.src2, self.src3]),
            _ => (vec![], vec![]),
        };
        let v = Vals { defs, uses, imm: self.imm, enc: self.enc, group: self.width.bits(), ..Vals::default() };
        args(roles, flags, &v, ssa, "x86.shld_rrri")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let w = ROW_WIDTH.get(d.row).copied().unwrap_or_default();
        let Some((roles, flags)) = spec(w) else { return Err(ParseError::new(0, format!("x86.shld_rrri：没有 {} 位的形式", w.bits()))) };
        let v = bind(&p.sdm_rows(), roles, flags, d, ssa, p, "x86.shld_rrri")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(match w {
            OpWidth::W16 => Self { src1: u.next(), src2: u.next().unwrap_or_default(), src3: u.next().unwrap_or_default(), imm: v.imm, enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() },
            OpWidth::W32 => Self { src2: u.next().unwrap_or_default(), src3: u.next().unwrap_or_default(), imm: v.imm, enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() },
            OpWidth::W64 => Self { src2: u.next().unwrap_or_default(), src3: u.next().unwrap_or_default(), imm: v.imm, enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() },
            _ => Self::default(),
        })
    }
}
