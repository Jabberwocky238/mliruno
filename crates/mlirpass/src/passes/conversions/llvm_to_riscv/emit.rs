//! 生成 riscv 指令的小工具：都插在被转换的 op 之前，结果是虚拟寄存器。不是 pass。
//!
//! 值的约定：比 XLEN 窄的整数在寄存器里**符号扩展**到 XLEN（RV64 的 `i8` / `i16` / `i32`，RV32 的 `i8` / `i16`），
//! `i1` 为 0 / 1，与 XLEN 等宽的整数、`index`、`ptr` 占满。这样有符号、无符号比较都能直接用 `slt` / `sltu`，
//! `sext` 不用指令；只有回绕的运算要补一次扩展。
//!
//! XLEN 由 [`Emit`] 带着（[`Emit::new`] 为 RV64，[`Emit::with_xlen`] 指定）：RV32 没有 `*w` 指令，立即数移位用
//! `*_rv32`，比 32 位宽的整数放不进寄存器（[`Class::of_xlen`] 为 `None`）。
//!
//! 两倍 XLEN 宽的整数（RV32 的 `i64`、RV64 的 `i128`，见 [`wide`]）放在一对寄存器里：低半、高半（[`Emit::pair`]）。
//! 转换后的值是 `builtin.unrealized_conversion_cast (低, 高) -> iN`；块参数、实参、返回值都按两个寄存器排
//! （[`Class::parts`]）。

use mlircontext::{Dim, FloatKind, Op, OpId, ShapedKind, Type, ValueId};
use mlirformat::dialects::riscv::{self, Fpr, Gpr, Hi20, Lo12, Symbol};
use mlirformat::dialects::{arith, index, llvm};

use super::super::Cast;
use super::super::llvm_lower::{normalize, parse_int};
use crate::Rewriter;

/// RV64 的寄存器宽
pub(in super::super) const RV64: u32 = 64;

/// RV32 的寄存器宽
pub(in super::super) const RV32: u32 = 32;

/// 寄存器类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Class {
    /// 通用寄存器，值的位宽（指针为 64）
    X(u32),
    /// 浮点寄存器：单精度 / 双精度
    F32,
    F64,
    /// 半精度（`f16` / `bf16`）：没有 Zfh，放在通用寄存器里，位样式同 `i16`（符号扩展）；硬浮点约定传参时
    /// NaN-boxing 进浮点寄存器（高 16 位全 1，同 LLVM）
    H,
}

impl Class {
    /// llvm 类型放在哪类寄存器；放不下（向量、聚合、`i128` …）为 `None`
    pub(super) fn of(t: &Type<'_>) -> Option<Self> {
        Self::of_xlen(t, RV64)
    }

    /// 同 [`Class::of`]，寄存器宽 `xlen`（32 / 64）：`index`、指针占满，比 `xlen` 宽的整数放不下
    pub(in super::super) fn of_xlen(t: &Type<'_>, xlen: u32) -> Option<Self> {
        match t {
            Type::Integer { width, .. } if *width <= xlen => Some(Self::X(*width)),
            Type::Index => Some(Self::X(xlen)),
            Type::Float(FloatKind::F16 | FloatKind::BF16) => Some(Self::H),
            Type::Float(FloatKind::F32) => Some(Self::F32),
            Type::Float(FloatKind::F64) => Some(Self::F64),
            Type::Extended(e) if &*e.name == "llvm.ptr" => Some(Self::X(xlen)),
            // 已经在通用寄存器里的值（如帧里的地址，作调用的实参）
            _ if Gpr::try_from(t).is_ok() => Some(Self::X(xlen)),
            // 步长都是静态的有秩 memref：元素 0 的地址（偏移已算进去），见 `arith_to_riscv/memref.rs`
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => {
                let (strides, _) = crate::behaviors::strides_and_offset(t)?;
                strides.iter().all(|&s| s != Dim::DYNAMIC).then_some(Self::X(xlen))
            }
            _ => None,
        }
    }

    /// 类型 `t` 的值占的各个寄存器：放得下的一个；两倍 XLEN 宽的整数两个（低半、高半，见 [`wide`]）
    pub(in super::super) fn parts(t: &Type<'_>, xlen: u32) -> Option<alloc::vec::Vec<Self>> {
        match Self::of_xlen(t, xlen) {
            Some(c) => Some(alloc::vec![c]),
            None => wide(t, xlen).map(|_| alloc::vec![Self::X(xlen), Self::X(xlen)]),
        }
    }

    /// 虚拟寄存器类型
    pub(in super::super) fn virt(self) -> Type<'static> {
        match self {
            Self::X(_) | Self::H => Gpr::default().into(),
            Self::F32 | Self::F64 => Fpr::default().into(),
        }
    }

    /// 整数位宽；浮点为 `None`
    pub(in super::super) const fn width(self) -> Option<u32> {
        match self {
            Self::X(w) => Some(w),
            _ => None,
        }
    }
}

/// 符号引用里的名字（`@".str"` 这类不是裸标识符的带着引号）去掉引号，同 `sym_name`
pub(in super::super) fn symbol_name(s: &str) -> alloc::string::String {
    alloc::string::String::from(s.strip_prefix('"').and_then(|x| x.strip_suffix('"')).unwrap_or(s))
}

/// 两倍 XLEN 宽的整数（RV32 的 `i64`、RV64 的 `i128`）：放在一对寄存器里，返回位宽；其余为 `None`
pub(in super::super) fn wide(t: &Type<'_>, xlen: u32) -> Option<u32> {
    match t {
        Type::Integer { width, .. } if *width == 2 * xlen => Some(*width),
        _ => None,
    }
}

/// 12 位有符号立即数放得下
pub(in super::super) const fn fits12(v: i64) -> bool {
    -2048 <= v && v < 2048
}

/// `v` 的低 `w` 位（`w` ≤ 64）按有符号数读
const fn normalize128(v: i128, w: u32) -> i64 {
    ((v << (128 - w)) >> (128 - w)) as i64
}

/// 往被转换的 op 前插指令
pub(in super::super) struct Emit<'r, 's, 'a> {
    pub(in super::super) rw: &'r mut Rewriter<'s, 'a>,
    at: OpId,
    xlen: u32,
}

impl<'r, 's, 'a> Emit<'r, 's, 'a> {
    /// RV64
    pub(super) fn new(rw: &'r mut Rewriter<'s, 'a>, at: OpId) -> Self {
        Self::with_xlen(rw, at, RV64)
    }

    /// 寄存器宽 `xlen`（[`RV32`] / [`RV64`]）
    pub(in super::super) fn with_xlen(rw: &'r mut Rewriter<'s, 'a>, at: OpId, xlen: u32) -> Self {
        Self { rw, at, xlen }
    }

    /// 寄存器宽
    pub(in super::super) const fn xlen(&self) -> u32 {
        self.xlen
    }

    /// 插入位置：指令插在这个 op 之前
    pub(in super::super) const fn at(&self) -> OpId {
        self.at
    }

    /// 类型 `t` 放在哪类寄存器（按本处的寄存器宽）
    pub(in super::super) fn class(&self, t: &Type<'_>) -> Option<Class> {
        Class::of_xlen(t, self.xlen)
    }

    /// 插一条指令，返回它
    pub(in super::super) fn op<T: Op<'a>>(&mut self, t: &T) -> OpId {
        self.rw.create(t, self.at)
    }

    /// 插一条单结果的指令，返回结果
    pub(in super::super) fn v<T: Op<'a>>(&mut self, t: &T) -> ValueId {
        let n = self.rw.create(t, self.at);
        self.rw.ssa().op(n).result(0)
    }

    /// llvm 值 `v` 在寄存器里的值（类型换成虚拟寄存器；`v` 已转换过时取转换后的）
    pub(in super::super) fn get(&mut self, v: ValueId) -> Option<ValueId> {
        let c = self.class(self.rw.ssa().value(v).ty())?;
        let virt = c.virt();
        // 转换前已是同一类的物理寄存器（如一对寄存器里的零寄存器 x0）：直接用，免得留下转不掉的 x0 → llvm → 虚拟寄存器
        if let Some(cast) = self.rw.ssa().value(v).defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>()
            && let [input] = cast.inputs[..]
            && let (Type::Extended(a), Type::Extended(b)) = (self.rw.ssa().value(input).ty(), &virt)
            && a.name == b.name
        {
            return Some(input);
        }
        Some(Cast::to(self.rw, v, &virt, self.at))
    }

    /// 值 `v` 占的各个寄存器里的值（见 [`Class::parts`]）
    pub(in super::super) fn parts(&mut self, v: ValueId) -> Option<alloc::vec::Vec<ValueId>> {
        if self.class(self.rw.ssa().value(v).ty()).is_some() {
            return Some(alloc::vec![self.get(v)?]);
        }
        let (lo, hi) = self.pair(v)?;
        Some(alloc::vec![lo, hi])
    }

    /// 两倍 XLEN 宽的整数 `v`（见 [`wide`]）的（低半，高半）：常量直接放进寄存器；已转换的取转换前的一对值；
    /// 否则插一个一转二的转换（定义 `v` 的 op 转换后由 `ReconcileUnrealizedCasts` 接上）
    pub(in super::super) fn pair(&mut self, v: ValueId) -> Option<(ValueId, ValueId)> {
        wide(self.rw.ssa().value(v).ty(), self.xlen)?;
        if let Some(k) = self.const_wide(v) {
            let x = self.xlen;
            let (lo, hi) = (normalize128(k, x), normalize128(k >> x, x));
            let lo = if lo == 0 { self.zero() } else { self.li(lo) };
            let hi = if hi == 0 { self.zero() } else { self.li(hi) };
            return Some((lo, hi));
        }
        let g: Type<'static> = Gpr::default().into();
        let at = self.at;
        let p = Cast::to_many(self.rw, v, &[g.clone(), g], at);
        Some((p[0], p[1]))
    }

    /// 值 `v` 若是两倍 XLEN 宽的整数常量（`llvm.mlir.constant` / `arith.constant`），它的值
    pub(in super::super) fn const_wide(&self, v: ValueId) -> Option<i128> {
        let ssa = self.rw.ssa();
        let value = if let Some(c) = ssa.value(v).defining::<llvm::ConstantOp>() {
            c.value
        } else if let Some(c) = ssa.value(v).defining::<arith::Constant>() {
            c.value
        } else {
            return None;
        };
        let w = wide(ssa.value(v).ty(), self.xlen)?;
        let mlircontext::Attribute::Int { lit, .. } = &value else { return None };
        let lit = lit.trim();
        let k = match lit.strip_prefix("0x").or_else(|| lit.strip_prefix("0X")) {
            Some(h) => u128::from_str_radix(h, 16).ok()? as i128,
            None => match lit.strip_prefix('-') {
                Some(d) => (d.parse::<u128>().ok()? as i128).wrapping_neg(),
                None => lit.parse::<u128>().ok()? as i128,
            },
        };
        Some(if w >= 128 { k } else { (k << (128 - w)) >> (128 - w) })
    }

    /// 两倍 XLEN 宽的结果（低半 `lo`、高半 `hi`）替换单结果 op `op`。物理寄存器里的半（`x0` …）先拷到虚拟
    /// 寄存器：先于定义建的一转二转换（见 [`Emit::pair`]）是按虚拟寄存器类型建的，类型对上才能接上
    pub(in super::super) fn replace_pair(&mut self, op: OpId, lo: ValueId, hi: ValueId) {
        let virt: Type<'static> = Gpr::default().into();
        let mut parts = [lo, hi];
        for p in &mut parts {
            if *self.rw.ssa().value(*p).ty() != virt {
                *p = self.mv_to(*p, Gpr::default());
            }
        }
        Cast::replace_many(self.rw, op, &parts);
    }

    /// 值 `v` 若是整数常量（`llvm.mlir.constant`、`arith.constant`、`index.constant`、`index.bool.constant`），
    /// 按其位宽规范化后的值
    pub(in super::super) fn const_int(&self, v: ValueId) -> Option<i64> {
        let ssa = self.rw.ssa();
        let (value, ty) = if let Some(c) = ssa.value(v).defining::<llvm::ConstantOp>() {
            (c.value, c.res)
        } else if let Some(c) = ssa.value(v).defining::<arith::Constant>() {
            (c.value, c.result)
        } else if let Some(c) = ssa.value(v).defining::<index::ConstantOp>() {
            (c.value, c.result)
        } else if let Some(c) = ssa.value(v).defining::<index::BoolConstantOp>() {
            (c.value, c.result)
        } else {
            return None;
        };
        let w = self.class(&ty)?.width()?;
        let raw = match &value {
            mlircontext::Attribute::Int { lit, .. } => parse_int(lit)?,
            mlircontext::Attribute::Bool(b) => i64::from(*b),
            _ => return None,
        };
        Some(normalize(raw, w))
    }

    /// 所在函数入口块里物理寄存器 `r` 的 live-in（没有就添一个入口块参数）：x0、ra
    pub(in super::super) fn live_in(&mut self, r: Gpr) -> ValueId {
        let entry = self.entry();
        let ty: Type<'static> = r.into();
        // 按寄存器比（读入的类型与构造的类型表示不同）
        if let Some(&v) = self.rw.ssa().block(entry).args().iter().find(|&&v| Gpr::try_from(self.rw.ssa().value(v).ty()) == Ok(r)) {
            return v;
        }
        self.rw.add_arg(entry, ty)
    }

    /// x0
    pub(in super::super) fn zero(&mut self) -> ValueId {
        self.live_in(Gpr::ZERO)
    }

    /// 所在函数的入口块（函数头还没换时是 `llvm.func`）
    fn entry(&self) -> mlircontext::BlockId {
        let ssa = self.rw.ssa();
        let f = ssa.op(self.at).ancestors().find(|&o| matches!(ssa.op(o).name(), "func.func" | "llvm.func")).expect("转换的 op 在函数里");
        ssa.region(ssa.op(f).region(0)).blocks()[0]
    }

    // ---- 整数 ----

    pub(in super::super) fn addi(&mut self, a: ValueId, imm: i64) -> ValueId {
        self.v(&riscv::Addi { rs1: a, imm: Lo12::Imm(imm), ..Default::default() })
    }

    pub(super) fn addiw(&mut self, a: ValueId, imm: i64) -> ValueId {
        self.v(&riscv::Addiw { rs1: a, imm: Lo12::Imm(imm), ..Default::default() })
    }

    pub(in super::super) fn andi(&mut self, a: ValueId, imm: i64) -> ValueId {
        self.v(&riscv::Andi { rs1: a, imm: Lo12::Imm(imm), ..Default::default() })
    }

    pub(in super::super) fn xori(&mut self, a: ValueId, imm: i64) -> ValueId {
        self.v(&riscv::Xori { rs1: a, imm: Lo12::Imm(imm), ..Default::default() })
    }

    pub(in super::super) fn slli(&mut self, a: ValueId, sh: u8) -> ValueId {
        if self.xlen == RV32 {
            return self.v(&riscv::SlliRv32 { rs1: a, shamt: sh, ..Default::default() });
        }
        self.v(&riscv::Slli { rs1: a, shamt: sh, ..Default::default() })
    }

    pub(in super::super) fn srli(&mut self, a: ValueId, sh: u8) -> ValueId {
        if self.xlen == RV32 {
            return self.v(&riscv::SrliRv32 { rs1: a, shamt: sh, ..Default::default() });
        }
        self.v(&riscv::Srli { rs1: a, shamt: sh, ..Default::default() })
    }

    pub(in super::super) fn srai(&mut self, a: ValueId, sh: u8) -> ValueId {
        if self.xlen == RV32 {
            return self.v(&riscv::SraiRv32 { rs1: a, shamt: sh, ..Default::default() });
        }
        self.v(&riscv::Srai { rs1: a, shamt: sh, ..Default::default() })
    }

    pub(in super::super) fn add(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::Add { rs1: a, rs2: b, ..Default::default() })
    }

    pub(in super::super) fn sub(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::Sub { rs1: a, rs2: b, ..Default::default() })
    }

    pub(in super::super) fn and(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::And { rs1: a, rs2: b, ..Default::default() })
    }

    pub(in super::super) fn or(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::Or { rs1: a, rs2: b, ..Default::default() })
    }

    pub(in super::super) fn xor(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::Xor { rs1: a, rs2: b, ..Default::default() })
    }

    pub(in super::super) fn mul(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::Mul { rs1: a, rs2: b, ..Default::default() })
    }

    pub(in super::super) fn mulhu(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::Mulhu { rs1: a, rs2: b, ..Default::default() })
    }

    pub(in super::super) fn sll(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::Sll { rs1: a, rs2: b, ..Default::default() })
    }

    pub(in super::super) fn srl(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::Srl { rs1: a, rs2: b, ..Default::default() })
    }

    pub(in super::super) fn sra(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::Sra { rs1: a, rs2: b, ..Default::default() })
    }

    pub(in super::super) fn slt(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::Slt { rs1: a, rs2: b, ..Default::default() })
    }

    pub(in super::super) fn sltu(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&riscv::Sltu { rs1: a, rs2: b, ..Default::default() })
    }

    /// `x == 0`（`seqz`）
    pub(in super::super) fn seqz(&mut self, a: ValueId) -> ValueId {
        self.v(&riscv::Sltiu { rs1: a, imm: Lo12::Imm(1), ..Default::default() })
    }

    /// `x != 0`（`snez`）
    pub(in super::super) fn snez(&mut self, a: ValueId) -> ValueId {
        let z = self.zero();
        self.sltu(z, a)
    }

    /// `-x`
    pub(in super::super) fn neg(&mut self, a: ValueId) -> ValueId {
        let z = self.zero();
        self.sub(z, a)
    }

    /// 寄存器拷贝（`mv`），结果为 `rd`（虚拟或物理）
    pub(in super::super) fn mv_to(&mut self, a: ValueId, rd: Gpr) -> ValueId {
        self.v(&riscv::Addi { rs1: a, rd, imm: Lo12::Imm(0), ..Default::default() })
    }

    /// 浮点寄存器拷贝（`fmv.s` / `fmv.d`），结果为 `rd`
    pub(in super::super) fn fmv_to(&mut self, a: ValueId, rd: Fpr, double: bool) -> ValueId {
        if double { self.v(&riscv::FsgnjD { rs1: a, rs2: a, rd }) } else { self.v(&riscv::FsgnjS { rs1: a, rs2: a, rd }) }
    }

    /// 常量放进寄存器（同 LLVM `RISCVMatInt` 的基本序列：`addi` / `lui`+`addiw` / 递归 + `slli` + `addi`）
    /// RV32 时 `v` 取低 32 位（`lui` + `addi`）
    pub(in super::super) fn li(&mut self, v: i64) -> ValueId {
        let v = if self.xlen == RV32 { normalize(v, 32) } else { v };
        if fits12(v) {
            let z = self.zero();
            return self.addi(z, v);
        }
        let lo = normalize(v, 12);
        if v == i64::from(v as i32) {
            let hi = ((v - lo) >> 12) & 0xF_FFFF;
            let r = self.v(&riscv::Lui { imm: Hi20::Imm(hi), ..Default::default() });
            return match lo {
                0 => r,
                _ if self.xlen == RV32 => self.addi(r, lo),
                _ => self.addiw(r, lo),
            };
        }
        let hi52 = (v as u64).wrapping_add(0x800) >> 12;
        let tz = hi52.trailing_zeros();
        let shift = 12 + tz;
        let hi = normalize((hi52 >> tz) as i64, 64 - shift);
        let r = self.li(hi);
        let r = self.slli(r, shift as u8);
        if lo == 0 { r } else { self.addi(r, lo) }
    }

    /// 低 `w` 位符号扩展到 XLEN
    pub(in super::super) fn sext(&mut self, a: ValueId, w: u32) -> ValueId {
        let x = self.xlen;
        match w {
            32 if x == RV64 => self.addiw(a, 0),
            w if w < x => {
                let t = self.slli(a, (x - w) as u8);
                self.srai(t, (x - w) as u8)
            }
            _ => a,
        }
    }

    /// 低 `w` 位零扩展到 XLEN
    pub(in super::super) fn zext(&mut self, a: ValueId, w: u32) -> ValueId {
        let x = self.xlen;
        match w {
            1 => self.andi(a, 1),
            8 => self.andi(a, 255),
            w if w < x => {
                let t = self.slli(a, (x - w) as u8);
                self.srli(t, (x - w) as u8)
            }
            _ => a,
        }
    }

    /// 全局符号的地址（`lla`：`auipc %pcrel_hi` + `addi %pcrel_lo`）
    pub(in super::super) fn lla(&mut self, name: &str) -> ValueId {
        let hi = self.v(&riscv::Auipc { imm: Hi20::Symbol(Symbol { name: name.into(), addend: 0 }), ..Default::default() });
        self.v(&riscv::Addi { rs1: hi, imm: Lo12::PcrelLo(hi), ..Default::default() })
    }
}

