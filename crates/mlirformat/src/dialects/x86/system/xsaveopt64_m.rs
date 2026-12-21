//! `x86.xsaveopt64_m`：`xsaveopt64`（内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `xsaveopt64`
#[mlir::op(
    "x86.xsaveopt64_m",
    generic_only,
    mcfmt = "REX.W 0F AE /6",
    asmfmt = "xsaveopt64 m",
    op_en = "M",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Xsaveopt64M {
    /// 隐式读的 `edx`
    pub edx: ValueId,
    /// 隐式读的 `eax`
    pub eax: ValueId,
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
}

const ROLES: &[Role] = &[Role::Mem];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(32), 2), (Opnd::R(32), 0)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Xsaveopt64M {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.edx, self.eax], mem: Mem::of(self.base, self.index, &self.addr), ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.xsaveopt64_m")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.xsaveopt64_m")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { edx: u.next().unwrap_or_default(), eax: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), ..Self::default() })
    }
}
