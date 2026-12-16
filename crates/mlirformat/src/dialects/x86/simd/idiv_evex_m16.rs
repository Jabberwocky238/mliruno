//! `x86.idiv_evex_m16`：`idiv`（内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use super::super::reg::{Eflags, Gpr};
use super::super::mem::{Addr, Mem};
use super::super::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use super::super::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `idiv`
#[mlir::op(
    "x86.idiv_evex_m16",
    generic_only,
    mcfmt = "EVEX.128.66.MAP4.W0 F7 /7",
    asmfmt = "{evex} idiv m16",
    op_en = "M",
    disp8n = "1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct IdivEvexM16 {
    /// 隐式读的 `ax`
    pub ax: ValueId,
    /// 隐式读的 `dx`
    pub dx: ValueId,
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 隐式写的 `ax`
    #[dtype]
    pub ax_out: Gpr,
    /// 隐式写的 `dx`
    #[dtype]
    pub dx_out: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Mem];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::R(16), 0), (Opnd::R(16), 2)], defs: &[(Opnd::R(16), 0), (Opnd::R(16), 2)], kwb: false };

impl<'a> SdmInsn<'a> for IdivEvexM16 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.ax_out.to_type(), self.dx_out.to_type(), self.eflags.to_type()], uses: vec![self.ax, self.dx], mem: Mem::of(self.base, self.index, &self.addr), ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.idiv_evex_m16")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.idiv_evex_m16")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { ax: u.next().unwrap_or_default(), dx: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), ax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), dx_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
