//! `x86.movabs_mf32`：`movabs`（内存、写死的操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use super::super::mem::{Addr, Mem};
use super::super::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use super::super::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `movabs`
#[mlir::op(
    "x86.movabs_mf32",
    generic_only,
    mcfmt = "A3 io o32",
    asmfmt = "movabs m32, <eax>",
    op_en = "AF",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovabsMf32 {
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

const ROLES: &[Role] = &[Role::Mem, Role::Fixed];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(32), 0)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for MovabsMf32 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.eax], mem: Mem::of(self.base, self.index, &self.addr), ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.movabs_mf32")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.movabs_mf32")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { eax: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), ..Self::default() })
    }
}
