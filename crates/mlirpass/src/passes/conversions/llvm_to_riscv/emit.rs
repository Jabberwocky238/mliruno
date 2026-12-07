//! 生成 riscv 指令的小工具：都插在被转换的 op 之前，结果是虚拟寄存器。不是 pass。
//!
//! 值的约定（RV64）：`i8` / `i16` / `i32` 的值在寄存器里**符号扩展**到 64 位，`i1` 为 0 / 1，`i64` / `ptr` 占满。
//! 这样有符号、无符号比较都能直接用 `slt` / `sltu`，`sext` 不用指令；只有回绕的运算要补一次扩展。

use mlircontext::{FloatKind, Op, OpId, Type, ValueId};
use mlirformat::dialects::riscv::{self, Fpr, Gpr, Hi20, Lo12, Symbol};

use super::super::Cast;
use crate::Rewriter;

/// 寄存器类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    /// 通用寄存器，值的位宽（指针为 64）
    X(u32),
    /// 浮点寄存器：单精度 / 双精度
    F32,
    F64,
}

impl Class {
    /// llvm 类型放在哪类寄存器；放不下（向量、聚合、`i128` …）为 `None`
    pub(super) fn of(t: &Type<'_>) -> Option<Self> {
        match t {
            Type::Integer { width, .. } if *width <= 64 => Some(Self::X(*width)),
            Type::Index => Some(Self::X(64)),
            Type::Float(FloatKind::F32) => Some(Self::F32),
            Type::Float(FloatKind::F64) => Some(Self::F64),
            Type::Extended(e) if &*e.name == "llvm.ptr" => Some(Self::X(64)),
            _ => None,
        }
    }

    /// 虚拟寄存器类型
    pub(super) fn virt(self) -> Type<'static> {
        match self {
            Self::X(_) => Gpr::default().into(),
            Self::F32 | Self::F64 => Fpr::default().into(),
        }
    }

    /// 整数位宽；浮点为 `None`
    pub(super) const fn width(self) -> Option<u32> {
        match self {
            Self::X(w) => Some(w),
            _ => None,
        }
    }
}

/// 12 位有符号立即数放得下
pub(super) const fn fits12(v: i64) -> bool {
    -2048 <= v && v < 2048
}

/// 把 `v` 截到 `w` 位再按有符号解释（`i1` 按无符号：0 / 1）
pub(super) const fn normalize(v: i64, w: u32) -> i64 {
    if w >= 64 {
        v
    } else if w == 1 {
        v & 1
    } else {
        (v << (64 - w)) >> (64 - w)
    }
}

/// 往被转换的 op 前插指令
pub(super) struct Emit<'r, 's, 'a> {
    pub(super) rw: &'r mut Rewriter<'s, 'a>,
    at: OpId,
}

impl<'r, 's, 'a> Emit<'r, 's, 'a> {
    pub(super) fn new(rw: &'r mut Rewriter<'s, 'a>, at: OpId) -> Self {
        Self { rw, at }
    }

    /// 插一条指令，返回它
    pub(super) fn op<T: Op<'a>>(&mut self, t: &T) -> OpId {
        self.rw.create(t, self.at)
    }

    /// 插一条单结果的指令，返回结果
    pub(super) fn v<T: Op<'a>>(&mut self, t: &T) -> ValueId {
        let n = self.rw.create(t, self.at);
        self.rw.ssa().result(n, 0)
    }

    /// llvm 值 `v` 在寄存器里的值（类型换成虚拟寄存器；`v` 已转换过时取转换后的）
    pub(super) fn get(&mut self, v: ValueId) -> Option<ValueId> {
        let c = Class::of(self.rw.ssa().value_type(v))?;
        Some(Cast::to(self.rw, v, &c.virt(), self.at))
    }

    /// llvm 值 `v` 若是整数常量，按其位宽规范化后的值
    pub(super) fn const_int(&self, v: ValueId) -> Option<i64> {
        let c = self.rw.def::<mlirformat::dialects::llvm::ConstantOp>(v)?;
        let w = Class::of(&c.res)?.width()?;
        let raw = match &c.value {
            mlircontext::Attribute::Int { lit, .. } => parse_int(lit)?,
            mlircontext::Attribute::Bool(b) => i64::from(*b),
            _ => return None,
        };
        Some(normalize(raw, w))
    }

    /// 所在函数入口块里物理寄存器 `r` 的 live-in（没有就添一个入口块参数）：x0、ra
    pub(super) fn live_in(&mut self, r: Gpr) -> ValueId {
        let entry = self.entry();
        let ty: Type<'static> = r.into();
        // 按寄存器比（读入的类型与构造的类型表示不同）
        if let Some(&v) = self.rw.ssa().args(entry).iter().find(|&&v| Gpr::try_from(self.rw.ssa().value_type(v)) == Ok(r)) {
            return v;
        }
        self.rw.add_arg(entry, ty)
    }

    /// x0
    pub(super) fn zero(&mut self) -> ValueId {
        self.live_in(Gpr::ZERO)
    }

    /// 所在函数的入口块（函数头还没换时是 `llvm.func`）
    fn entry(&self) -> mlircontext::BlockId {
        let ssa = self.rw.ssa();
        let f = ssa.ancestors(self.at).find(|&o| matches!(ssa.name(o), "func.func" | "llvm.func")).expect("转换的 op 在函数里");
        ssa.blocks(ssa.region(f, 0))[0]
    }

    // ---- 整数 ----

    pub(super) fn addi(&mut self, a: ValueId, imm: i64) -> ValueId {
        self.v(&riscv::Addi { rs1: a, imm: Lo12::Imm(imm), ..Default::default() })
    }

    pub(super) fn addiw(&mut self, a: ValueId, imm: i64) -> ValueId {
        self.v(&riscv::Addiw { rs1: a, imm: Lo12::Imm(imm), ..Default::default() })
    }

    pub(super) fn andi(&mut self, a: ValueId, imm: i64) -> ValueId {
        self.v(&riscv::Andi { rs1: a, imm: Lo12::Imm(imm), ..Default::default() })
    }

    pub(super) fn xori(&mut self, a: ValueId, imm: i64) -> ValueId {
        self.v(&riscv::Xori { rs1: a, imm: Lo12::Imm(imm), ..Default::default() })
    }

    pub(super) fn slli(&mut self, a: ValueId, sh: u8) -> ValueId {
        self.v(&riscv::Slli { rs1: a, shamt: sh, ..Default::default() })
    }

    pub(super) fn srli(&mut self, a: ValueId, sh: u8) -> ValueId {
        self.v(&riscv::Srli { rs1: a, shamt: sh, ..Default::default() })
    }

    pub(super) fn srai(&mut self, a: ValueId, sh: u8) -> ValueId {
        self.v(&riscv::Srai { rs1: a, shamt: sh, ..Default::default() })
    }

    pub(super) fn add(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::Add { rs1: a, rs2: b, ..Default::default() })
    }

    pub(super) fn sub(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::Sub { rs1: a, rs2: b, ..Default::default() })
    }

    pub(super) fn and(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::And { rs1: a, rs2: b, ..Default::default() })
    }

    pub(super) fn or(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::Or { rs1: a, rs2: b, ..Default::default() })
    }

    pub(super) fn xor(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::Xor { rs1: a, rs2: b, ..Default::default() })
    }

    pub(super) fn mul(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::Mul { rs1: a, rs2: b, ..Default::default() })
    }

    pub(super) fn slt(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::Slt { rs1: a, rs2: b, ..Default::default() })
    }

    pub(super) fn sltu(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::Sltu { rs1: a, rs2: b, ..Default::default() })
    }

    /// `x == 0`（`seqz`）
    pub(super) fn seqz(&mut self, a: ValueId) -> ValueId {
        self.v(&riscv::Sltiu { rs1: a, imm: Lo12::Imm(1), ..Default::default() })
    }

    /// `x != 0`（`snez`）
    pub(super) fn snez(&mut self, a: ValueId) -> ValueId {
        let z = self.zero();
        self.sltu(z, a)
    }

    /// `-x`
    pub(super) fn neg(&mut self, a: ValueId) -> ValueId {
        let z = self.zero();
        self.sub(z, a)
    }

    /// 寄存器拷贝（`mv`），结果为 `rd`（虚拟或物理）
    pub(super) fn mv_to(&mut self, a: ValueId, rd: Gpr) -> ValueId {
        self.v(&riscv::Addi { rs1: a, rd, imm: Lo12::Imm(0), ..Default::default() })
    }

    /// 浮点寄存器拷贝（`fmv.s` / `fmv.d`），结果为 `rd`
    pub(super) fn fmv_to(&mut self, a: ValueId, rd: Fpr, double: bool) -> ValueId {
        if double { self.v(&riscv::FsgnjD { rs1: a, rs2: a, rd }) } else { self.v(&riscv::FsgnjS { rs1: a, rs2: a, rd }) }
    }

    /// 常量放进寄存器（同 LLVM `RISCVMatInt` 的基本序列：`addi` / `lui`+`addiw` / 递归 + `slli` + `addi`）
    pub(super) fn li(&mut self, v: i64) -> ValueId {
        if fits12(v) {
            let z = self.zero();
            return self.addi(z, v);
        }
        let lo = normalize(v, 12);
        if v == i64::from(v as i32) {
            let hi = ((v - lo) >> 12) & 0xF_FFFF;
            let r = self.v(&riscv::Lui { imm: Hi20::Imm(hi), ..Default::default() });
            return if lo == 0 { r } else { self.addiw(r, lo) };
        }
        let hi52 = (v as u64).wrapping_add(0x800) >> 12;
        let tz = hi52.trailing_zeros();
        let shift = 12 + tz;
        let hi = normalize((hi52 >> tz) as i64, 64 - shift);
        let r = self.li(hi);
        let r = self.slli(r, shift as u8);
        if lo == 0 { r } else { self.addi(r, lo) }
    }

    /// 低 `w` 位符号扩展到 64 位（`w` 为 8 / 16 / 32）
    pub(super) fn sext(&mut self, a: ValueId, w: u32) -> ValueId {
        match w {
            32 => self.addiw(a, 0),
            w if w < 64 => {
                let t = self.slli(a, (64 - w) as u8);
                self.srai(t, (64 - w) as u8)
            }
            _ => a,
        }
    }

    /// 低 `w` 位零扩展到 64 位
    pub(super) fn zext(&mut self, a: ValueId, w: u32) -> ValueId {
        match w {
            1 => self.andi(a, 1),
            8 => self.andi(a, 255),
            w if w < 64 => {
                let t = self.slli(a, (64 - w) as u8);
                self.srli(t, (64 - w) as u8)
            }
            _ => a,
        }
    }

    /// 全局符号的地址（`lla`：`auipc %pcrel_hi` + `addi %pcrel_lo`）
    pub(super) fn lla(&mut self, name: &str) -> ValueId {
        let hi = self.v(&riscv::Auipc { imm: Hi20::Symbol(Symbol { name: name.into(), addend: 0 }), ..Default::default() });
        self.v(&riscv::Addi { rs1: hi, imm: Lo12::PcrelLo(hi), ..Default::default() })
    }
}

/// 整数常量的原文（`42`、`-1`、`0x10`）
pub(super) fn parse_int(lit: &str) -> Option<i64> {
    let lit = lit.trim();
    let (neg, body) = lit.strip_prefix('-').map_or((false, lit), |b| (true, b));
    let v = if let Some(h) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
        u64::from_str_radix(h, 16).ok()? as i64
    } else {
        body.parse::<u64>().ok()? as i64
    };
    Some(if neg { v.wrapping_neg() } else { v })
}
