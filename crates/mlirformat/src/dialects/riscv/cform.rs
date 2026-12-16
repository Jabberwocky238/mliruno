//! 压缩指令 op（C 扩展；每种 16 位形式一个 op：`riscv.c_addi`、`riscv.c_lw` …）的共用实现。不是 op。
//!
//! 编码表与汇编读写在 `rvc.rs`（[`Rvc`]）。这些 op 注册了，C 扩展就算启用：汇编 `c.xxx` 与 16 位机器码由它们读入，
//! 基础 op 编码时也据此决定能否压成 16 位。
//!
//! - 寄存器必须是物理寄存器（压缩编码对寄存器有约束：`x8`–`x15`、rd 等于 rs1、基址为 sp 等）。
//! - 源按 operand 次序：`rs1`、`rs2`；存数为（数据，基址）。有结果的是 rd（`c.jalr` 的结果是 ra）。
//! - IR 文字：` %rs1 [imm = 1] : !riscv.x<10> -> !riscv.x<10>`；没有立即数的不写属性。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Interners, Operation, OperationState, Ty, Type, ValueId, NamedAttr};

use super::common::{IrParts, ir_parse, ir_print, reg_of, reg_phys};
use super::reg::{AnyReg, Fpr, Gpr, Reg};
use super::rvc::{Ops, Rvc, Shape};
use crate::{AsmCursor, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// 一种压缩形式的 op
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) rvc: Rvc,
}

/// 各压缩 op 共有的字段
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// 源（按 operand 次序）
    pub(super) srcs: Vec<ValueId>,
    /// 结果的寄存器
    pub(super) rd: Option<AnyReg>,
    pub(super) imm: i64,
}

/// 源的角色
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Src {
    Rs1,
    /// rs2；存数时是数据寄存器
    Rs2,
}

/// 结果
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rd {
    None,
    X,
    F,
}

impl Form {
    pub(super) const fn pattern(&self) -> (u64, u64) {
        self.rvc.pattern()
    }

    fn srcs(&self) -> &'static [Src] {
        match self.rvc {
            Rvc::Nop | Rvc::Ebreak | Rvc::Li | Rvc::Lui => &[],
            Rvc::Mv => &[Src::Rs2],
            Rvc::Sub | Rvc::Xor | Rvc::Or | Rvc::And | Rvc::Subw | Rvc::Addw | Rvc::Add => &[Src::Rs1, Src::Rs2],
            r if r.shape() == Shape::Store => &[Src::Rs2, Src::Rs1],
            _ => &[Src::Rs1],
        }
    }

    fn rd(&self) -> Rd {
        match self.rvc {
            Rvc::Nop | Rvc::Ebreak | Rvc::Jr => Rd::None,
            r if r.shape() == Shape::Store => Rd::None,
            r if r.shape() == Shape::Load && r.fp_data() => Rd::F,
            _ => Rd::X,
        }
    }

    /// 源 `s` 是浮点寄存器（浮点存数的数据）
    fn fp_src(&self, s: Src) -> bool {
        s == Src::Rs2 && self.rvc.fp_data()
    }

    pub(super) fn state<'a>(&self, f: &Fields, itn: &mlircontext::Interners) -> OperationState<'a> {
        let mut s = OperationState::default().operands(f.srcs.iter().copied());
        if let Some(r) = f.rd {
            s = s.result_ty(itn.legacy_ty(&Type::from(r)));
        }
        let attrs = if self.rvc.has_imm() { alloc::vec![NamedAttr::int("imm", f.imm)] } else { Vec::new() };
        OperationState { attrs, ..s }
    }

    /// 结果类型读回寄存器（须与本形式的类一致）
    fn rd_of(&self, types: &[Ty], itn: &Interners) -> Result<Option<AnyReg>, ()> {
        match (self.rd(), types) {
            (Rd::None, []) => Ok(None),
            (Rd::X, [t]) => Gpr::try_from(itn.legacy_type(*t)).map(|g| Some(AnyReg::X(g))),
            (Rd::F, [t]) => Fpr::try_from(itn.legacy_type(*t)).map(|r| Some(AnyReg::F(r))),
            _ => Err(()),
        }
    }

    pub(super) fn from_op(&self, op: &Operation<'_>, itn: &Interners) -> Result<Fields, ()> {
        if &**op.name() != self.op || op.operands().len() != self.srcs().len() {
            return Err(());
        }
        let imm = if self.rvc.has_imm() { op.int_attr(itn, "imm").ok_or(())? } else { 0 };
        Ok(Fields { srcs: op.operands().to_vec(), rd: self.rd_of(op.result_types(), itn)?, imm })
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let names: &[&str] = if self.rvc.has_imm() { &["imm"] } else { &[] };
        let IrParts { operands, attrs, results, .. } = ir_parse(ssa, p, self.srcs().len(), names)?;
        let Ok(rd) = self.rd_of(&results, ssa.interners()) else { return p.err("结果的个数或寄存器类不对") };
        let imm = match (self.rvc.has_imm(), attrs.first().copied().flatten()) {
            (false, _) => 0,
            (true, Some(v)) => v,
            (true, None) => return p.err("应为立即数 `imm`"),
        };
        Ok(Fields { srcs: operands, rd, imm })
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let attrs: Vec<(&str, i64)> = if self.rvc.has_imm() { alloc::vec![("imm", f.imm)] } else { Vec::new() };
        let results: Vec<Type<'_>> = f.rd.map(Type::from).into_iter().collect();
        ir_print(ssa, p, &f.srcs, None, &attrs, &results)
    }

    /// 字段换成编码用的物理编号
    fn ops(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Ops, PrintError> {
        let mut o = Ops { imm: f.imm, ..Ops::default() };
        for (&s, &v) in self.srcs().iter().zip(&f.srcs) {
            let n = if self.fp_src(s) { reg_phys(reg_of::<Fpr>(ssa, v, self.op)?, self.op)? } else { reg_phys(reg_of::<Gpr>(ssa, v, self.op)?, self.op)? } as u8;
            match s {
                Src::Rs1 => o.rs1 = n,
                Src::Rs2 => o.rs2 = n,
            }
        }
        o.rd = match f.rd {
            None => 0,
            Some(AnyReg::X(g)) => reg_phys(g, self.op)? as u8,
            Some(AnyReg::F(r)) => reg_phys(r, self.op)? as u8,
        };
        Ok(o)
    }

    /// 读到的物理编号建成字段（读寄存器、登记写）
    fn build<'a>(&self, ssa: &mut SsaCfg<'a>, read: &mut dyn FnMut(&mut SsaCfg<'a>, u32, Type<'a>) -> ValueId, def: &mut dyn FnMut(Option<u32>), o: &Ops) -> Fields {
        let mut srcs = Vec::with_capacity(self.srcs().len());
        for &s in self.srcs() {
            let n = match s {
                Src::Rs1 => o.rs1,
                Src::Rs2 => o.rs2,
            };
            srcs.push(if self.fp_src(s) {
                let r = Fpr::f(n);
                read(ssa, r.unit(), r.ty())
            } else {
                let r = Gpr::x(n);
                read(ssa, r.unit(), r.ty())
            });
        }
        let rd = match self.rd() {
            Rd::None => None,
            Rd::X => Some(AnyReg::X(Gpr::x(o.rd))),
            Rd::F => Some(AnyReg::F(Fpr::f(o.rd))),
        };
        match rd {
            Some(AnyReg::X(g)) => def(g.def_unit()),
            Some(AnyReg::F(r)) => def(r.def_unit()),
            None => {}
        }
        Fields { srcs, rd, imm: o.imm }
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        if m != self.rvc.mnemonic() {
            return p.err(format!("不是 {}", self.rvc.mnemonic()));
        }
        let o = self.rvc.asm_parse(p)?;
        let mut defs = Vec::new();
        let f = self.build(ssa, &mut |s, u, t| p.read_reg(s, u, t), &mut |d| defs.push(d), &o);
        for d in defs {
            p.def_reg(d);
        }
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        self.rvc.asm_print(&self.ops(f, ssa)?)
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        if p.peek_bytes().len() < 2 {
            return p.err("不足 2 字节");
        }
        let w = p.peek_u64_le() as u16;
        let Some(o) = self.rvc.decode(w) else { return p.err(format!("不是 {} 的编码", self.rvc.mnemonic())) };
        p.advance(2);
        let mut defs = Vec::new();
        let f = self.build(ssa, &mut |s, u, t| p.read_reg(s, u, t), &mut |d| defs.push(d), &o);
        for d in defs {
            p.def_reg(d);
        }
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>, out: &mut McOut<'_>) -> Result<(), PrintError> {
        let o = self.ops(f, ssa)?;
        let h = self.rvc.encode(&o).ok_or_else(|| PrintError::new(format!("{}: 这些寄存器 / 立即数编不成 {}", self.op, self.rvc.mnemonic())))?;
        out.u16_le(h);
        Ok(())
    }
}
