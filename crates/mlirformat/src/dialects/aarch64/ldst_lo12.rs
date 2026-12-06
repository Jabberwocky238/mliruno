//! 访存的 `:lo12:` 符号偏移一族的共用实现：`ldr x0, [x1, :lo12:foo]` 等。不是 op。
//!
//! - 编码同无符号偏移形式（`size 111 0 01 opc imm12 Rn Rt`，见 `ldst_imm.rs`），imm12 先填 0，登记 fixup
//!   `ldst<8|16|32|64>_lo12`（按访问字节数缩放），由 mlirtarget 成为重定位。
//! - 字段是符号而不是数，所以与数值形式分成两个 op（数值 op 结构体保持 `Copy`）；机器码只会读成数值形式，
//!   本族没有解码模式。
//! - 寄存器与 `ldst_imm.rs` 相同：存数读 Rt、Rn，取数读 Rn 写 Rt；Rn 编号 31 为 SP，Rt 编号 31 为零寄存器。
//! - IR 文字：取数 ` %n, @foo+8 : !aarch64.x<1> -> !aarch64.x<0>`；存数 ` %t, %n, @foo [sf = 1] : !aarch64.x<2>, !aarch64.x<1> -> ()`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Operation, OperationState, Type, ValueId};

use super::branch::ldst_lo12;
use super::common::{asm_gpr, gpr_read, int, int_attr, name, phys};
use super::ldst_imm::Variant;
use super::reg::{Gpr, R31};
use super::symbol::Symbol;
use crate::{AsmCursor, Cursor, McOut, ParseError, PrintError, Printer, SsaCfg, Target};

/// 一族中的成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    pub(super) store: bool,
    pub(super) variants: &'static [Variant],
}

/// 各成员共有的字段
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// 存数的数据
    pub(super) data: ValueId,
    /// 取数的结果寄存器
    pub(super) rt: Gpr,
    /// 存数的数据位宽
    pub(super) wide: bool,
    pub(super) rn: ValueId,
    pub(super) sym: Symbol,
}

impl Form {
    /// 存数且有 W / X 两种变体时 IR 带 `sf`
    const fn has_sf(&self) -> bool {
        self.store && self.variants.len() > 1
    }

    fn width(&self, f: &Fields) -> bool {
        if self.store { f.wide } else { f.rt.wide }
    }

    fn variant(&self, wide: bool) -> Option<Variant> {
        self.variants.iter().copied().find(|v| v.wide == wide)
    }

    fn check(&self, f: &Fields) -> Result<Variant, &'static str> {
        self.variant(self.width(f)).ok_or("该数据类型没有这种位宽")
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let mut attrs = f.sym.attrs();
        if self.has_sf() {
            attrs.insert(0, int("sf", f.wide.into()));
        }
        let st = OperationState { attrs, ..OperationState::default() };
        if self.store { st.operand(f.data).operand(f.rn) } else { st.operand(f.rn).result(f.rt.into()) }
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let sym = Symbol::from_attrs(op)?.ok_or(())?;
        let f = match (self.store, op.operands(), op.result_types()) {
            (true, &[data, rn], []) => {
                let wide = if self.has_sf() { int_attr(op, "sf")? == 1 } else { self.variants[0].wide };
                Fields { data, wide, rn, sym, ..Fields::default() }
            }
            (false, &[rn], [t]) => Fields { rt: Gpr::try_from(t)?, rn, sym, ..Fields::default() },
            _ => return Err(()),
        };
        self.check(&f).map_err(|_| ())?;
        Ok(f)
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let mut f = Fields::default();
        let values: Vec<ValueId> = if self.store {
            let d = p.value(ssa)?;
            p.expect(",")?;
            alloc::vec![d, p.value(ssa)?]
        } else {
            alloc::vec![p.value(ssa)?]
        };
        p.expect(",")?;
        f.sym = Symbol::ir_parse(p)?;
        if self.has_sf() {
            p.expect("[")?;
            if !p.eat_kw("sf") {
                return p.err("应为属性 `sf`");
            }
            p.expect("=")?;
            f.wide = match p.number::<u8>()? {
                0 => false,
                1 => true,
                _ => return p.err("sf 只能是 0 / 1"),
            };
            p.expect("]")?;
        } else if self.store {
            f.wide = self.variants[0].wide;
        }
        p.expect(":")?;
        for (i, &v) in values.iter().enumerate() {
            if i > 0 {
                p.expect(",")?;
            }
            let t = p.ty()?;
            p.typed(ssa, v, t);
        }
        p.expect("->")?;
        if self.store {
            (f.data, f.rn) = (values[0], values[1]);
            p.expect("(")?;
            p.expect(")")?;
        } else {
            f.rn = values[0];
            let Ok(rt) = Gpr::try_from(&p.ty()?) else { return p.err("结果必须是 !aarch64.x / !aarch64.w") };
            f.rt = rt;
        }
        self.check(&f).or_else(|e| p.err(e))?;
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let ty = |v: ValueId| format!("{}", ssa.value_type(v));
        if self.store {
            let sf = if self.has_sf() { format!(" [sf = {}]", u8::from(f.wide)) } else { String::new() };
            format!(" {}, {}, {}{sf} : {}, {} -> ()", p.value(f.data), p.value(f.rn), f.sym.ir(), ty(f.data), ty(f.rn))
        } else {
            format!(" {}, {} : {} -> {}", p.value(f.rn), f.sym.ir(), ty(f.rn), Type::from(f.rt))
        }
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rt = asm_gpr(p, R31::Zr)?;
        if self.variant(rt.wide).is_none() {
            return p.err("该数据类型没有这种位宽");
        }
        p.expect(",")?;
        p.expect("[")?;
        let rn = asm_gpr(p, R31::Sp)?;
        if !rn.wide {
            return p.err("基址必须是 x 寄存器或 sp");
        }
        p.expect(",")?;
        p.expect(":lo12:")?;
        let sym = Symbol::asm_parse(p)?;
        p.expect("]")?;
        p.end_line()?;
        let data = if self.store { p.read_reg(ssa, rt.unit(R31::Zr), rt.into()) } else { ValueId::default() };
        let n = p.read_reg(ssa, rn.unit(R31::Sp), rn.into());
        if !self.store {
            p.def_reg(rt.def_unit(R31::Zr));
        }
        Ok(Fields { data, rt: if self.store { Gpr::default() } else { rt }, wide: self.store && rt.wide, rn: n, sym })
    }

    /// （数据寄存器，基址寄存器）
    fn regs(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<(Gpr, Gpr), PrintError> {
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let rt = if self.store { gpr_read(ssa, f.data, f.wide, self.op)? } else { f.rt };
        Ok((rt, gpr_read(ssa, f.rn, true, self.op)?))
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let (rt, rn) = self.regs(f, ssa)?;
        Ok(format!("{} {}, [{}, :lo12:{}]", self.mnemonic, name(rt, R31::Zr, self.op)?, name(rn, R31::Sp, self.op)?, f.sym.asm()))
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let (rt, rn) = self.regs(f, ssa)?;
        let v = self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        out.u32_le(v.size << 30 | 0x3900_0000 | v.opc << 22 | phys(rn, self.op)? << 5 | phys(rt, self.op)?);
        out.fixup(0, ldst_lo12(v.size), Target::Symbol(f.sym.name.clone()), f.sym.addend);
        Ok(())
    }
}
