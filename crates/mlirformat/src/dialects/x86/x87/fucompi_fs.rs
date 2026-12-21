//! `x86.fucompi_fs`：`fucompi`（写死的操作数、x87 的 st(i)）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, X87};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `fucompi`
#[mlir::op(
    "x86.fucompi_fs",
    generic_only,
    mcfmt = "DF /5",
    asmfmt = "fucompi <st>, st2",
    op_en = "FM"
)]
#[derive(PartialEq)]
pub struct FucompiFs {
    /// 隐式读的 `x87`
    pub x87: ValueId,
    /// x87 栈里的下标：`st(i)`
    #[attr]
    pub st: u8,
    /// 隐式写的 `x87`
    #[dtype]
    pub x87_out: X87,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Fixed, Role::St];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::X87, 0)], defs: &[(Opnd::X87, 0)], kwb: false };

impl<'a> SdmInsn<'a> for FucompiFs {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.x87_out.to_type(), self.eflags.to_type()], uses: vec![self.x87], st: self.st, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.fucompi_fs")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.fucompi_fs")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { x87: u.next().unwrap_or_default(), st: v.st, x87_out: t.next().and_then(|x| X87::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
