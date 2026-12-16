//! `x86.mulx_rrm64`：`mulx`（寄存器、寄存器、内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use super::super::reg::{Gpr};
use super::super::mem::{Addr, Mem};
use super::super::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use super::super::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `mulx`
#[mlir::op(
    "x86.mulx_rrm64",
    generic_only,
    mcfmt = "VEX.128.F2.0F38.W1 F6 /r | EVEX.128.F2.0F38.W1 F6 /r",
    asmfmt = "mulx r64, r64, m64 | mulx r64, r64, m64",
    op_en = "RVM",
    disp8n = "1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MulxRrm64 {
    /// 隐式读的 `rdx`
    pub rdx: ValueId,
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
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
    /// 结果寄存器
    #[dtype]
    pub dst2: Gpr,
}

const ROLES: &[Role] = &[Role::Def, Role::Def, Role::Mem];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(64), 2)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for MulxRrm64 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type(), self.dst2.to_type()], uses: vec![self.rdx], mem: Mem::of(self.base, self.index, &self.addr), enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.mulx_rrm64")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.mulx_rrm64")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { rdx: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), dst2: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
