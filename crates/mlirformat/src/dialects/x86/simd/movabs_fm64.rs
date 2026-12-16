//! `x86.movabs_fm64`：`movabs`（写死的操作数、内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use super::super::reg::{Gpr};
use super::super::mem::{Addr, Mem};
use super::super::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use super::super::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `movabs`
#[mlir::op(
    "x86.movabs_fm64",
    generic_only,
    mcfmt = "REX.W A1 io",
    asmfmt = "movabs <rax>, m64",
    op_en = "FA",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovabsFm64 {
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 隐式写的 `rax`
    #[dtype]
    pub rax_out: Gpr,
}

const ROLES: &[Role] = &[Role::Fixed, Role::Mem];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[(Opnd::R(64), 0)], kwb: false };

impl<'a> SdmInsn<'a> for MovabsFm64 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.rax_out.to_type()], mem: Mem::of(self.base, self.index, &self.addr), ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.movabs_fm64")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.movabs_fm64")?;
        let mut t = v.defs.iter();
        Ok(Self { base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
