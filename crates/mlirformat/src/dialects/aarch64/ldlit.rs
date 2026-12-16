//! PC 相对字面量一族的共用实现：`ldr`（W / X）、`ldrsw`、`prfm` 的字面量形式（`ldr x0, foo` / `ldr x0, #8`）。不是 op。
//!
//! ```text
//! opc(2) 011 0 00 imm19 Rt      opc：00 ldr w，01 ldr x，10 ldrsw，11 prfm（Rt 为 prfop）
//! ```
//!
//! - 目标是符号时字段先填 0，登记 fixup `ld_lo19`，由 mlirtarget 成为重定位；反汇编得到已知偏移，直接编码。
//!   `ldr x0, =foo`（字面量池）要 mlirtarget 的数据段，暂不支持。
//! - 取数写 Rt（编号 31 为零寄存器），不读寄存器。
//! - IR 文字：` @foo+8 : -> !aarch64.x<0>`、` +12 [prfop = 0] : -> ()`

use alloc::format;
use alloc::string::String;

use mlircontext::{Interners, Operation, OperationState, Type, NamedAttr};

use super::branch::{LD_LO19, decode_offset, encode_offset};
use super::common::{asm_gpr, name, phys};
use super::prefetch::{asm_prfop, prfop_name};
use super::reg::{Gpr, R31};
use super::symbol::PcRel;
use crate::{AsmCursor, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg, Target};

/// 一族中的成员
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Ldr,
    Ldrsw,
    Prfm,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    pub(super) kind: Kind,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// 取数的结果寄存器
    pub(super) rt: Gpr,
    /// `prfm` 的预取操作
    pub(super) prfop: u8,
    pub(super) target: PcRel,
}

impl Form {
    /// 编码的 opc
    fn opc(&self, f: &Fields) -> u32 {
        match self.kind {
            Kind::Ldr => f.rt.wide as u32,
            Kind::Ldrsw => 2,
            Kind::Prfm => 3,
        }
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        let opc = match self.kind {
            Kind::Ldr => 0,
            Kind::Ldrsw => 2,
            Kind::Prfm => 3,
        };
        (0xFF00_0000, (opc << 30 | 0x1800_0000) as u64)
    }

    fn check(&self, f: &Fields) -> Result<(), String> {
        match self.kind {
            Kind::Ldrsw if !f.rt.wide => return Err(String::from("ldrsw 的目的必须是 x 寄存器")),
            Kind::Prfm if f.prfop >= 32 => return Err(String::from("预取操作应在 0..32")),
            _ => {}
        }
        if let PcRel::Offset(o) = f.target {
            encode_offset(o, 19)?;
        }
        Ok(())
    }

    pub(super) fn state<'a>(&self, f: &Fields, itn: &mlircontext::Interners) -> OperationState<'a> {
        let mut attrs = f.target.attrs();
        if self.kind == Kind::Prfm {
            attrs.push(NamedAttr::int("prfop", f.prfop.into()));
            OperationState { attrs, ..OperationState::default() }
        } else {
            OperationState { attrs, ..OperationState::default() }.result_ty(itn.legacy_ty(&Type::from(f.rt)))
        }
    }

    pub(super) fn from_op(&self, op: &Operation<'_>, itn: &Interners) -> Result<Fields, ()> {
        if &**op.name() != self.op || !op.operands().is_empty() {
            return Err(());
        }
        let mut f = Fields { target: PcRel::from_attrs(op, itn)?, ..Fields::default() };
        match (self.kind, op.result_types()) {
            (Kind::Prfm, []) => f.prfop = u8::try_from(op.int_attr(itn, "prfop").ok_or(())?).map_err(|_| ())?,
            (Kind::Ldr | Kind::Ldrsw, [t]) => f.rt = Gpr::try_from(itn.legacy_type(*t))?,
            _ => return Err(()),
        }
        self.check(&f).map_err(|_| ())?;
        Ok(f)
    }

    pub(super) fn ir_parse<'a>(&self, _ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let mut f = Fields { target: PcRel::ir_parse(p)?, ..Fields::default() };
        if self.kind == Kind::Prfm {
            p.expect("[")?;
            if !p.eat_kw("prfop") {
                return p.err("应为属性 `prfop`");
            }
            p.expect("=")?;
            f.prfop = p.number::<u8>()?;
            p.expect("]")?;
        }
        p.expect(":")?;
        p.expect("->")?;
        if self.kind == Kind::Prfm {
            p.expect("(")?;
            p.expect(")")?;
        } else {
            let Ok(rt) = Gpr::try_from(&p.ty()?) else { return p.err("结果必须是 !aarch64.x / !aarch64.w") };
            f.rt = rt;
        }
        self.check(&f).or_else(|e| p.err(e))?;
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, _ssa: &SsaCfg<'_>, _p: &Printer<'_>) -> String {
        match self.kind {
            Kind::Prfm => format!(" {} [prfop = {}] : -> ()", f.target.ir(), f.prfop),
            _ => format!(" {} : -> {}", f.target.ir(), Type::from(f.rt)),
        }
    }

    pub(super) fn asm_parse<'a>(&self, _ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let mut f = Fields::default();
        if self.kind == Kind::Prfm {
            f.prfop = asm_prfop(p)?;
        } else {
            f.rt = asm_gpr(p, R31::Zr)?;
        }
        p.expect(",")?;
        f.target = PcRel::asm_parse(p)?;
        self.check(&f).or_else(|e| p.err(e))?;
        p.end_line()?;
        if self.kind != Kind::Prfm {
            p.def_reg(f.rt.def_unit(R31::Zr));
        }
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields) -> Result<String, PrintError> {
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let first = if self.kind == Kind::Prfm { prfop_name(f.prfop) } else { name(f.rt, R31::Zr, self.op)? };
        Ok(format!("{} {first}, {}", self.mnemonic, f.target.asm()))
    }

    pub(super) fn mc_parse<'a>(&self, _ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        let opc = word >> 30;
        let ok = word & 0x3F00_0000 == 0x1800_0000
            && match self.kind {
                Kind::Ldr => opc < 2,
                Kind::Ldrsw => opc == 2,
                Kind::Prfm => opc == 3,
            };
        if !ok {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let mut f = Fields { target: PcRel::Offset(decode_offset(word >> 5 & 0x7_FFFF, 19)), ..Fields::default() };
        if self.kind == Kind::Prfm {
            f.prfop = (word & 31) as u8;
        } else {
            f.rt = Gpr { wide: opc != 0, num: Some((word & 31) as u8) };
            p.def_reg(f.rt.def_unit(R31::Zr));
        }
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, out: &mut McOut) -> Result<(), PrintError> {
        let err = |e: String| PrintError::new(format!("{}: {e}", self.op));
        self.check(f).map_err(err)?;
        let rt = if self.kind == Kind::Prfm { u32::from(f.prfop) } else { phys(f.rt, self.op)? };
        let base = self.opc(f) << 30 | 0x1800_0000 | rt;
        match &f.target {
            PcRel::Symbol(s) => {
                out.u32_le(base);
                out.fixup(0, LD_LO19, Target::Symbol(s.name.clone()), s.addend);
            }
            PcRel::Offset(o) => out.u32_le(base | encode_offset(*o, 19).map_err(err)? << 5),
        }
        Ok(())
    }
}

