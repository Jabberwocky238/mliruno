//! 生成 aarch64 指令的小工具：都插在被转换的 op 之前，结果是虚拟寄存器。不是 pass。
//!
//! 值的约定（同 `llvm_to_riscv`）：整数与指针都放在 64 位的 `x` 寄存器里，`i8` / `i16` / `i32` **符号扩展**到 64 位，
//! `i1` 为 0 / 1。这样比较只用 64 位的 `cmp`，`sext` 不用指令；只有回绕的运算要补一次扩展。浮点放 `s` / `d`。
//!
//! 编号 31 的 live-in：入口块里**第一个** `!aarch64.x<31>` 参数是进入函数时的 `sp`，其余的是零寄存器
//! （寄存器分配按此认 `sp`，见 `aarch64_regalloc.rs`），所以零寄存器总在 `sp` 之后添。

use mlircontext::{FloatKind, Op, OpId, Type, ValueId};
use mlirformat::dialects::aarch64::{self, Cond, FloatReg, FpSize, Fpr, Gpr, Lo12, PcRel, Symbol};

use super::super::Cast;
use super::super::llvm_lower::{normalize, parse_int};
use crate::Rewriter;

/// 64 位虚拟通用寄存器
pub(super) const XV: Gpr = Gpr { wide: true, num: None };
/// 零寄存器 / sp 的编号
pub(super) const R31: u8 = 31;

/// 寄存器类
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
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
            Self::X(_) => XV.into(),
            Self::F32 => Fpr { size: FpSize::S, num: None }.into(),
            Self::F64 => Fpr { size: FpSize::D, num: None }.into(),
        }
    }

    /// 整数位宽；浮点为 `None`
    pub(super) const fn width(self) -> Option<u32> {
        match self {
            Self::X(w) => Some(w),
            _ => None,
        }
    }

    /// 浮点的大小
    pub(super) const fn fp(self) -> Option<FpSize> {
        match self {
            Self::F32 => Some(FpSize::S),
            Self::F64 => Some(FpSize::D),
            Self::X(_) => None,
        }
    }
}

/// 浮点虚拟寄存器
pub(super) const fn fv(size: FpSize) -> FloatReg {
    FloatReg { size, num: None }
}

/// 64 位的逻辑立即数（`and` / `orr` / `eor` 的 `#imm`）能编码：某个 2..64 位的元素重复而成，元素是一段循环连续的 1
pub(super) fn logical_imm(v: u64) -> bool {
    if v == 0 || v == u64::MAX {
        return false;
    }
    let mut size = 64u32;
    while size > 2 {
        let half = size / 2;
        let mask = (1u64 << half) - 1;
        if (v & mask) != ((v >> half) & mask) {
            break;
        }
        size = half;
    }
    let mask = if size == 64 { u64::MAX } else { (1u64 << size) - 1 };
    let e = v & mask;
    // 循环右移一位后与自身异或：恰有两处变化即只有一段 1
    let rot = ((e >> 1) | (e << (size - 1))) & mask;
    (e ^ rot).count_ones() == 2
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

    /// 插一条指令，返回第一个结果
    pub(super) fn v<T: Op<'a>>(&mut self, t: &T) -> ValueId {
        let n = self.rw.create(t, self.at);
        self.rw.ssa().op_ref(n).result(0)
    }

    /// 插一条设标志的指令，返回标志（第二个结果）
    fn flags<T: Op<'a>>(&mut self, t: &T) -> ValueId {
        let n = self.rw.create(t, self.at);
        self.rw.ssa().op_ref(n).result(1)
    }

    /// llvm 值 `v` 在寄存器里的值（类型换成虚拟寄存器；`v` 已转换过时取转换后的）
    pub(super) fn get(&mut self, v: ValueId) -> Option<ValueId> {
        let c = Class::of(self.rw.ssa().value(v).ty())?;
        Some(Cast::to(self.rw, v, &c.virt(), self.at))
    }

    /// llvm 值 `v` 若是整数常量，按其位宽规范化后的值
    pub(super) fn const_int(&self, v: ValueId) -> Option<i64> {
        let c = self.rw.ssa().value(v).defining::<mlirformat::dialects::llvm::ConstantOp>()?;
        let w = Class::of(&c.res)?.width()?;
        let raw = match &c.value {
            mlircontext::Attribute::Int { lit, .. } => parse_int(lit)?,
            mlircontext::Attribute::Bool(b) => i64::from(*b),
            _ => return None,
        };
        Some(normalize(raw, w))
    }

    /// 所在函数的入口块（函数头还没换时是 `llvm.func`）
    fn entry(&self) -> mlircontext::BlockId {
        let ssa = self.rw.ssa();
        let f = ssa.op_ref(self.at).ancestors().find(|&o| matches!(ssa.op_ref(o).name(), "func.func" | "llvm.func")).expect("转换的 op 在函数里");
        ssa.region_ref(ssa.op_ref(f).region(0)).blocks()[0]
    }

    /// 入口块里第 `k` 个（从 0 起）`!aarch64.x<31>` 参数，不够就添
    fn r31(&mut self, k: usize) -> ValueId {
        let entry = self.entry();
        loop {
            let ssa = self.rw.ssa();
            let found: alloc::vec::Vec<ValueId> = ssa.block(entry).args().iter().copied().filter(|&v| Gpr::try_from(ssa.value(v).ty()) == Ok(Gpr::x(R31))).collect();
            if let Some(&v) = found.get(k) {
                return v;
            }
            self.rw.add_arg(entry, Gpr::x(R31).into());
        }
    }

    /// 进入函数时的 `sp`
    pub(super) fn sp(&mut self) -> ValueId {
        self.r31(0)
    }

    /// 零寄存器
    pub(super) fn zero(&mut self) -> ValueId {
        self.r31(1)
    }

    /// 入口块里物理寄存器 `r` 的 live-in（编号不为 31；没有就添一个入口块参数）
    pub(super) fn live_in(&mut self, r: Gpr) -> ValueId {
        let entry = self.entry();
        if let Some(&v) = self.rw.ssa().block(entry).args().iter().find(|&&v| Gpr::try_from(self.rw.ssa().value(v).ty()) == Ok(r)) {
            return v;
        }
        self.rw.add_arg(entry, r.into())
    }

    // ---- 整数 ----

    /// `a + c`（`c` 任意）
    pub(super) fn add_imm(&mut self, a: ValueId, c: i64) -> ValueId {
        self.add_imm_to(a, c, XV)
    }

    /// `rd = a + c`（`c` 任意；`a` / `rd` 可以是 sp）
    pub(super) fn add_imm_to(&mut self, a: ValueId, c: i64, rd: Gpr) -> ValueId {
        if (0..4096).contains(&c) {
            return self.v(&aarch64::AddImm { rn: a, rd, imm: Lo12::Imm(c), lsl12: false });
        }
        if (-4095..0).contains(&c) {
            return self.v(&aarch64::SubImm { rn: a, rd, imm12: (-c) as u16, lsl12: false });
        }
        let m = c.unsigned_abs();
        if m < 1 << 24 {
            // 高 12 位向上取整（先减多一点再加回，帧对象的最深处就是第一条的偏移），c 为正时直接分两段加
            if c > 0 {
                let t = self.v(&aarch64::AddImm { rn: a, rd, imm: Lo12::Imm((m >> 12) as i64), lsl12: true });
                return if m & 0xFFF == 0 { t } else { self.v(&aarch64::AddImm { rn: t, rd, imm: Lo12::Imm((m & 0xFFF) as i64), lsl12: false }) };
            }
            let hi = m.div_ceil(4096);
            let t = self.v(&aarch64::SubImm { rn: a, rd, imm12: hi as u16, lsl12: true });
            let back = hi * 4096 - m;
            return if back == 0 { t } else { self.v(&aarch64::AddImm { rn: t, rd, imm: Lo12::Imm(back as i64), lsl12: false }) };
        }
        let k = self.li(c);
        self.v(&aarch64::AddExt { rn: a, rm: k, rd, option: 3, amount: 0 })
    }

    pub(super) fn add(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&aarch64::AddShift { rn: a, rm: b, rd: XV, shift: 0, amount: 0 })
    }

    /// `a + (b << sh)`
    pub(super) fn add_lsl(&mut self, a: ValueId, b: ValueId, sh: u8) -> ValueId {
        self.v(&aarch64::AddShift { rn: a, rm: b, rd: XV, shift: 0, amount: sh })
    }

    pub(super) fn sub(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&aarch64::SubShift { rn: a, rm: b, rd: XV, shift: 0, amount: 0 })
    }

    pub(super) fn and(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&aarch64::AndShift { rn: a, rm: b, rd: XV, shift: 0, amount: 0 })
    }

    pub(super) fn or(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&aarch64::OrrShift { rn: a, rm: b, rd: XV, shift: 0, amount: 0 })
    }

    pub(super) fn xor(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&aarch64::EorShift { rn: a, rm: b, rd: XV, shift: 0, amount: 0 })
    }

    /// `a & imm`（`imm` 须能编码，见 [`logical_imm`]）
    pub(super) fn and_imm(&mut self, a: ValueId, imm: u64) -> ValueId {
        self.v(&aarch64::AndImm { rn: a, rd: XV, imm })
    }

    pub(super) fn mul(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let z = self.zero();
        self.v(&aarch64::Madd { rn: a, rm: b, ra: z, rd: XV, ..Default::default() })
    }

    /// `-a`
    pub(super) fn neg(&mut self, a: ValueId) -> ValueId {
        let z = self.zero();
        self.sub(z, a)
    }

    /// 逻辑左移常量位
    pub(super) fn lsl(&mut self, a: ValueId, s: u8) -> ValueId {
        if s == 0 {
            return a;
        }
        self.v(&aarch64::Ubfm { rn: a, rd: XV, immr: (64 - s) % 64, imms: 63 - s })
    }

    /// 逻辑右移常量位
    pub(super) fn lsr(&mut self, a: ValueId, s: u8) -> ValueId {
        if s == 0 {
            return a;
        }
        self.v(&aarch64::Ubfm { rn: a, rd: XV, immr: s, imms: 63 })
    }

    /// 算术右移常量位
    pub(super) fn asr(&mut self, a: ValueId, s: u8) -> ValueId {
        if s == 0 {
            return a;
        }
        self.v(&aarch64::Sbfm { rn: a, rd: XV, immr: s, imms: 63 })
    }

    /// 低 `w` 位符号扩展到 64 位
    pub(super) fn sext(&mut self, a: ValueId, w: u32) -> ValueId {
        if w >= 64 {
            return a;
        }
        self.v(&aarch64::Sbfm { rn: a, rd: XV, immr: 0, imms: (w - 1) as u8 })
    }

    /// 低 `w` 位零扩展到 64 位
    pub(super) fn zext(&mut self, a: ValueId, w: u32) -> ValueId {
        if w >= 64 {
            return a;
        }
        self.v(&aarch64::Ubfm { rn: a, rd: XV, immr: 0, imms: (w - 1) as u8 })
    }

    /// 寄存器拷贝（`mov`，即 `add rd, a, #0`），结果为 `rd`（虚拟或物理）
    pub(super) fn mv_to(&mut self, a: ValueId, rd: Gpr) -> ValueId {
        self.v(&aarch64::AddImm { rn: a, rd, imm: Lo12::Imm(0), lsl12: false })
    }

    /// 浮点寄存器拷贝（`fmov`），结果为 `rd`
    pub(super) fn fmv_to(&mut self, a: ValueId, rd: Fpr) -> ValueId {
        self.v(&aarch64::Fmov { rn: a, rd: FloatReg { size: rd.size, num: rd.num }, ..Default::default() })
    }

    /// 常量放进寄存器：`movz` / `movn` + `movk`，或 `orr xzr, #imm`
    pub(super) fn li(&mut self, v: i64) -> ValueId {
        let u = v as u64;
        let half = |x: u64, hw: u8| ((x >> (16 * hw)) & 0xFFFF) as u16;
        let zeros = (0..4).filter(|&hw| half(u, hw) == 0).count();
        let ones = (0..4).filter(|&hw| half(u, hw) == 0xFFFF).count();
        if zeros < 3 && ones < 3 && logical_imm(u) {
            let z = self.zero();
            return self.v(&aarch64::OrrImm { rn: z, rd: XV, imm: u });
        }
        let (mut r, skip) = if ones > zeros {
            // movn：从全 1 出发，第一个不是 0xFFFF 的半字（全是 0xFFFF 时取 0）
            let hw = (0..4).find(|&hw| half(u, hw) != 0xFFFF).unwrap_or(0);
            (self.v(&aarch64::Movn { rd: XV, imm16: !half(u, hw), hw }), (hw, 0xFFFF))
        } else {
            let hw = (0..4).find(|&hw| half(u, hw) != 0).unwrap_or(0);
            (self.v(&aarch64::Movz { rd: XV, imm16: half(u, hw), hw }), (hw, 0))
        };
        for hw in 0..4u8 {
            if hw != skip.0 && half(u, hw) != skip.1 {
                r = self.v(&aarch64::Movk { rd_in: r, rd: XV, imm16: half(u, hw), hw });
            }
        }
        r
    }

    // ---- 比较 ----

    /// `cmp a, b`，返回标志
    pub(super) fn cmp(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.flags(&aarch64::SubsShift { rn: a, rm: b, rd: Gpr::x(R31), shift: 0, amount: 0 })
    }

    /// `cmp a, #c`（`c` 放不进立即数时先放进寄存器），返回标志
    pub(super) fn cmp_imm(&mut self, a: ValueId, c: i64) -> ValueId {
        if (0..4096).contains(&c) {
            return self.flags(&aarch64::SubsImm { rn: a, rd: Gpr::x(R31), imm12: c as u16, lsl12: false });
        }
        if (-4095..0).contains(&c) {
            return self.flags(&aarch64::AddsImm { rn: a, rd: Gpr::x(R31), imm12: (-c) as u16, lsl12: false });
        }
        let k = self.li(c);
        self.cmp(a, k)
    }

    /// 条件成立为 1，否则 0（`cset`）
    pub(super) fn cset(&mut self, flags: ValueId, cond: u8) -> ValueId {
        let z = self.zero();
        self.v(&aarch64::Csinc { rn: z, rm: z, flags, rd: XV, cond: Cond(cond ^ 1), ..Default::default() })
    }

    // ---- 地址 ----

    /// 全局符号的地址（`adrp` + `add :lo12:`）
    pub(super) fn addr_of(&mut self, name: &str) -> ValueId {
        let sym = Symbol { name: name.into(), addend: 0 };
        let hi = self.v(&aarch64::Adrp { rd: XV, target: PcRel::Symbol(sym.clone()) });
        self.v(&aarch64::AddImm { rn: hi, rd: XV, imm: Lo12::Symbol(sym), lsl12: false })
    }
}
