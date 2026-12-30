//! 生成 x86 指令的小工具：都插在被转换的 op 之前，结果是虚拟寄存器。不是 pass。
//!
//! 值的约定（同 `llvm_to_aarch64`，[`AnyExt`]）：整数与指针都放在 64 位通用寄存器里，`i8` / `i16` / `i32` 的高位**不定义**，
//! 用 32 位形式运算（写结果时高 32 位清零），有符号比较 / 除余 / 算术右移等由公共层先扩展；`i1` 为 0 / 1。
//! 多余的 `movzx` / `mov r32, r32` / `movsx` 由 `x86_ext_elim` 删。
//! 浮点放 xmm（`f32` / `f64` 都是 `!x86.xmm`，指令按类挑 `ss` / `sd`）。
//!
//! x86 的指令大多是两地址的（结果与第一个源同一寄存器，寄存器分配按 `tied` 处理），这里照 SSA 写：结果是新值。
//! 读寄存器的位宽由指令定（同一寄存器可按别的位宽读），所以只有 `setcc` 的结果是 8 位类型，接着按 64 位读。
//! 条件标志是值（`!x86.eflags`）：产生标志的指令与读它的 `jcc` / `setcc` / `cmovcc` 之间不插改标志的指令。

use crate::behaviors::{Full, IntForm, Word};
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Dim, Op, OpId, ShapedKind, Ty, TypeData, ValueId, AttrData, Attr, StaticSingleAssignment, Context, TypeTrait};
use mlirformat::dialects::x86::{self, Addr, Disp, EncVariant, Gpr, Size, Symbol, VecWidth, Vreg};
use mlirformat::{Reg, ApInt, Shaped};

use crate::behaviors::{AnyExt, Dest, ISel, Ret, Test};
use mlircontext::At;
use super::ctrl::emit_call;
use mlirformat::dialects::llvm::ICmpPredicate;
use crate::passes::conversions::Cast;
use crate::layout::LlvmTy;
use crate::Rewriter;

/// 64 位虚拟通用寄存器
pub(super) const XV: Gpr = Gpr { size: Size::Q, num: None };
/// 虚拟 xmm 寄存器
pub(super) const VV: Vreg = Vreg { width: VecWidth::X, num: None, elem: None };
/// 栈指针
pub(super) const RSP: u8 = 4;

/// 条件码（`jcc` / `setcc` / `cmovcc` 的低 4 位；最低位取反即逻辑非）
pub(super) const CC_O: u8 = 0;
pub(super) const CC_B: u8 = 2;
pub(super) const CC_AE: u8 = 3;
pub(super) const CC_E: u8 = 4;
pub(super) const CC_NE: u8 = 5;
pub(super) const CC_BE: u8 = 6;
pub(super) const CC_A: u8 = 7;
pub(super) const CC_P: u8 = 10;
pub(super) const CC_NP: u8 = 11;
pub(super) const CC_L: u8 = 12;
pub(super) const CC_GE: u8 = 13;
pub(super) const CC_LE: u8 = 14;
pub(super) const CC_G: u8 = 15;

/// 寄存器类
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Class {
    /// 通用寄存器，值的位宽（指针为 64）
    X(u32),
    /// xmm：单精度 / 双精度
    F32,
    F64,
    /// xmm 里的向量：每道 `lane` 位，`float` 为浮点道，共 `bits` 位（`i1` 向量是比较结果的掩码，道宽 = 128 / 道数）。
    /// `bits` < 128 的是短向量（循环向量化里比最宽的道窄的值，SPEC 12.20）：放在 xmm 低位，只做读写与加宽 / 截断
    V { lane: u32, float: bool, bits: u32 },
}

impl Class {
    /// llvm 类型放在哪类寄存器；放不下（向量、聚合、`i128` …）为 `None`
    pub(super) fn of(ctx: &Context, t: Ty) -> Option<Self> {
        match ctx.ty_data(t) {
            TypeData::Integer { width, .. } if width <= &64 => Some(Self::X(*width)),
            &TypeData::Index => Some(Self::X(64)),
            &TypeData::Float(mlircontext::FloatKind::F32) => Some(Self::F32),
            &TypeData::Float(mlircontext::FloatKind::F64) => Some(Self::F64),
            _ if mlirformat::dialects::llvm::LlvmPtr::of(t, ctx).is_some() => Some(Self::X(64)),
            _ if let Some(s) = Shaped::of(t, ctx) && s.kind == ShapedKind::Vector => {
                let [Dim::Static(n)] = s.shape.as_deref()? else { return None };
                let n = u32::try_from(*n).ok()?;
                let (bits, float) = match ctx.ty_data(s.elem) {
                    TypeData::Integer { width: 1, .. } => (128 / n.max(1), false),
                    TypeData::Integer { width, .. } => (*width, false),
                    &TypeData::Float(mlircontext::FloatKind::F32) => (32, true),
                    &TypeData::Float(mlircontext::FloatKind::F64) => (64, true),
                    _ => return None,
                };
                let total = bits * n;
                (matches!(bits, 8 | 16 | 32 | 64) && matches!(total, 16 | 32 | 64 | 128)).then_some(Self::V { lane: bits, float, bits: total })
            }
            _ => None,
        }
    }

    /// 放在 xmm 里（标量浮点或向量）
    pub(super) const fn xmm(self) -> bool {
        !matches!(self, Self::X(_))
    }

    /// llvm 类型占的各个寄存器：标量一个；`i128` 两个（低半、高半）
    pub(super) fn parts(ctx: &Context, t: Ty) -> Option<Vec<Self>> {
        match Self::of(ctx, t) {
            Some(c) => Some(alloc::vec![c]),
            None if is_wide(ctx, t) => Some(alloc::vec![Self::X(64), Self::X(64)]),
            None => None,
        }
    }

    /// 虚拟寄存器类型
    pub(super) fn virt(self, ctx: &Context) -> Ty {
        match self {
            Self::X(_) => XV.ty(ctx),
            Self::F32 | Self::F64 | Self::V { .. } => VV.ty(ctx),
        }
    }

    /// 调用约定的分类
    pub(super) const fn abi(self) -> mlirformat::AbiClass {
        match self {
            Self::X(w) => mlirformat::AbiClass::Int(w),
            Self::F32 => mlirformat::AbiClass::F32,
            Self::F64 => mlirformat::AbiClass::F64,
            Self::V { bits, .. } => mlirformat::AbiClass::Vec(bits),
        }
    }

    /// 整数位宽；浮点为 `None`
    pub(super) const fn width(self) -> Option<u32> {
        match self {
            Self::X(w) => Some(w),
            _ => None,
        }
    }

    /// 浮点
    pub(super) const fn is_float(self) -> bool {
        matches!(self, Self::F32 | Self::F64)
    }
}

/// `i1` 向量（寄存器里每道展开成全 0 / 全 1，内存里是按位压紧的，不能直接存取）
pub(super) fn is_mask(ctx: &Context, t: Ty) -> bool {
    Shaped::of(t, ctx).is_some_and(|s| s.kind == ShapedKind::Vector && matches!(ctx.ty_data(s.elem), TypeData::Integer { width: 1, .. }))
}

/// `i128`
pub(super) fn is_wide(ctx: &Context, t: Ty) -> bool {
    matches!(ctx.ty_data(t), TypeData::Integer { width: 128, .. })
}

/// 放得进符号扩展的 32 位立即数
pub(super) fn imm32(v: i64) -> bool {
    i32::try_from(v).is_ok()
}

/// `[base + off]`。总按 64 位寻址：32 位运算的结果（`mov r32` 做的零扩展）类型是 `r32`，不写明就成了 32 位寻址，
/// 和在 32 位处截断（`zext(x) + k` 折成 `lea r, [r32 + k]`）
pub(super) fn at(off: i64) -> Addr {
    Addr { disp: Disp::Imm(off), a64: true, ..Addr::default() }
}

/// 物理寄存器 `n`（64 位）
pub(super) const fn phys(n: u8) -> Gpr {
    Gpr::q(n)
}

/// 物理 xmm `n`
pub(super) const fn xmm(n: u8) -> Vreg {
    Vreg::new(VecWidth::X, n)
}

/// 往被转换的 op 前插指令
/// 整数原语的形式是类型参数 `W`（[`Full`]：64 位；[`Word`]：32 位形式，写结果时高 32 位清零，同 aarch64 的 W）
pub(crate) struct Emit<'r, 's, 'a, W = Full> {
    pub(super) rw: &'r mut Rewriter<'s, 'a>,
    at: OpId,
    form: core::marker::PhantomData<fn() -> W>,
}

impl<'r, 's, 'a> Emit<'r, 's, 'a> {
    pub(super) fn new(rw: &'r mut Rewriter<'s, 'a>, at: OpId) -> Self {
        Self { rw, at, form: core::marker::PhantomData }
    }
}

impl<'r, 's, 'a, W: IntForm> Emit<'r, 's, 'a, W> {
    /// 整数原语的结果寄存器：64 位，或 32 位形式（[`Word`]）
    pub(super) fn rd(&self) -> Gpr {
        if W::W32 { Gpr { size: Size::D, num: None } } else { XV }
    }

    /// 比较 / 测试的宽度：64 位，或 32 位形式（[`Word`]，只看低 32 位）
    fn width(&self) -> x86::OpWidth {
        if W::W32 { x86::OpWidth::W32 } else { x86::OpWidth::W64 }
    }

    /// 物理寄存器 `n`（32 位形式时是它的低 32 位）
    fn phys_w(&self, n: u8) -> Gpr {
        if W::W32 { Gpr { size: Size::D, num: Some(n) } } else { phys(n) }
    }

    /// 本形式的位宽（64 / 32）
    pub(super) fn bits(&self) -> u32 {
        if W::W32 { 32 } else { 64 }
    }

    /// 同一处的 64 位形式发射器（重借用；给只收 64 位形式的辅助函数）
    pub(super) fn full(&mut self) -> Emit<'_, 's, 'a> {
        Emit { rw: &mut *self.rw, at: self.at, form: core::marker::PhantomData }
    }

    /// 插一条指令，返回它
    pub(super) fn op<T: Op>(&mut self, t: &T) -> OpId {
        self.rw.create(t, self.at)
    }

    /// 插一条指令，返回第 `i` 个结果
    pub(super) fn nth<T: Op>(&mut self, t: &T, i: usize) -> ValueId {
        let n = self.rw.create(t, self.at);
        self.rw.ssa().op(n).results()[i]
    }

    /// 插一条指令，返回第一个结果
    pub(super) fn v<T: Op>(&mut self, t: &T) -> ValueId {
        self.nth(t, 0)
    }

    /// 值 `v` 占的各个寄存器里的值（见 [`Class::parts`]）
    pub(super) fn parts(&mut self, ctx: &Context, v: ValueId) -> Option<Vec<ValueId>> {
        if Class::of(ctx, self.rw.ssa().value(v).ty()).is_some() {
            return Some(alloc::vec![self.get(v)?]);
        }
        if !is_wide(ctx, self.rw.ssa().value(v).ty()) {
            return None;
        }
        if let Some(c) = self.rw.ssa().value(v).defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>()
            && let [lo, hi] = c.inputs[..]
            && Gpr::from_type(ctx, self.rw.ssa().value(lo).ty()).is_ok()
            && Gpr::from_type(ctx, self.rw.ssa().value(hi).ty()).is_ok()
        {
            return Some(alloc::vec![lo, hi]);
        }
        let g: Ty = XV.ty(ctx);
        let at = self.at;
        Some(Cast::to_many(self.rw, v, &[g.clone(), g], at))
    }

    /// 所在函数的入口块（函数头还没换时是 `llvm.func`）
    fn entry(&self) -> mlircontext::BlockId {
        let ssa = self.rw.ssa();
        let f = ssa.op(self.at).ancestors().find(|&o| matches!(ssa.op(o).name(), "func.func" | "llvm.func")).expect("转换的 op 在函数里");
        ssa.region(ssa.op(f).regions()[0]).blocks()[0]
    }

    /// 入口块里物理寄存器 `r` 的 live-in（没有就添一个入口块参数）
    pub(super) fn live_in(&mut self, ctx: &Context, r: Gpr) -> ValueId {
        let entry = self.entry();
        if let Some(&v) = self.rw.ssa().block(entry).args().iter().find(|&&v| Gpr::from_type(ctx, self.rw.ssa().value(v).ty()) == Ok(r)) {
            return v;
        }
        let h_ty = r.ty(ctx);
        self.rw.add_arg(entry, h_ty)
    }

    /// 进入函数时的 `rsp`（返回地址在 `[rsp]`）
    pub(super) fn sp(&mut self, ctx: &Context) -> ValueId {
        self.live_in(ctx, phys(RSP))
    }

    // ---- 整数 ----

    /// `mov r<n>, imm`（物理寄存器 `n`）
    pub(super) fn li_to(&mut self, v: i64, n: u8) -> ValueId {
        self.v(&x86::MovRi { imm: v, rd: phys(n), ..Default::default() })
    }

    /// 拷进寄存器 `rd`（虚拟或物理）
    pub(super) fn mv_to(&mut self, a: ValueId, rd: Gpr) -> ValueId {
        self.v(&x86::MovRr { src: a, rd, ..Default::default() })
    }

    /// 拷进 xmm `rd`
    pub(super) fn fmv_to(&mut self, a: ValueId, rd: Vreg) -> ValueId {
        self.v(&x86::MovapsRr { src1: a, dst: rd, ..Default::default() })
    }

    /// `a + b * s`（`s` 为 1 / 2 / 4 / 8）
    pub(super) fn add_scaled(&mut self, a: ValueId, b: ValueId, s: u8) -> ValueId {
        self.v(&x86::LeaRm { base: Some(a), index: Some(b), addr: Addr { scale: s, ..at(0) }, width: x86::OpWidth::W64, dst: XV, ..Default::default() })
    }

    /// 移位量在寄存器里：拷进 `rcx`，按 `cl` 移（`k`：0 左移、1 逻辑右移、2 算术右移）
    pub(super) fn shift_var(&mut self, k: u8, a: ValueId, b: ValueId) -> ValueId {
        let cl = self.mv_to(b, phys(1));
        match k {
            0 => self.v(&x86::ShlRf { src1: a, cl, dst: self.rd(), ..Default::default() }),
            1 => self.v(&x86::ShrRf { src1: a, cl, dst: self.rd(), ..Default::default() }),
            _ => self.v(&x86::SarRf { src1: a, cl, dst: self.rd(), ..Default::default() }),
        }
    }

    /// 符号 `name` 的地址：`lea rd, [rip + name]`
    pub(super) fn addr_of(&mut self, name: &str) -> ValueId {
        let addr = Addr { rip: true, disp: Disp::Symbol(Symbol { name: String::from(name), addend: 0 }), ..Addr::default() };
        self.v(&x86::LeaRm { base: None, index: None, addr, width: x86::OpWidth::W64, dst: XV, ..Default::default() })
    }
}

impl<'s, 'a, W: IntForm> ISel<'s, 'a> for Emit<'_, 's, 'a, W> {
    type HighBits = AnyExt;

    /// 32 位形式（[`Word`]）：同一处的发射器（重借用）
    type W32<'e>
        = Emit<'e, 's, 'a, Word>
    where
        Self: 'e;

    fn w32(&mut self) -> Emit<'_, 's, 'a, Word> {
        Emit { rw: &mut *self.rw, at: self.at, form: core::marker::PhantomData }
    }


    fn replace(&mut self, op: OpId, with: &[ValueId]) {
        Cast::replace(self.rw, op, with);
    }

    fn replace_many(&mut self, op: OpId, parts: &[ValueId]) {
        Cast::replace_many(self.rw, op, parts);
    }

    /// 落空为 `fallthrough`，否则 `jmp`
    fn jump(&mut self, (dest, dest_args): Dest, fall: bool, at: At) {
        let rw = &mut *self.rw;
        if fall {
            rw.create_at(&x86::Fallthrough { dest, dest_args, ..Default::default() }, at);
        } else {
            rw.create_at(&x86::JmpRel32 { dest, dest_args, ..Default::default() }, at);
        }
    }

    /// `jcc`（取反即条件码最低位取反）；寄存器非零先 `test`
    fn cond_jump(&mut self, test: Test<ValueId>, negate: bool, (dest, dest_args): Dest, (fall, fall_args): Dest, at: At) {
        let width = Some(self.width());
        let rw = &mut *self.rw;
        let (flags, cond) = match test {
            Test::Flags(f, c) => (f, c),
            Test::Nonzero(v, low) => {
                let width = if low { Some(x86::OpWidth::W32) } else { width };
                let t = rw.create_at(&x86::TestRr { src1: v, src2: v, width, ..Default::default() }, at);
                (rw.ssa().op(t).results()[0], CC_NE)
            }
            // BIT_TEST 为假：通用层不会给出
            Test::Bit(..) => unreachable!("x86 不按一位跳转"),
        };
        let cond = if negate { cond ^ 1 } else { cond };
        rw.create_at(&x86::JccRel32 { flags, cond, dest, dest_args, fall, fall_args, ..Default::default() }, at);
    }

    fn cmp_at(&mut self, v: ValueId, rhs: Result<ValueId, i64>, at: At) -> ValueId {
        let width = Some(self.width());
        if rhs == Err(0)
            && let Some((x, k)) = and_only_for_flags(self.rw.ssa(), v)
        {
            let t = self.rw.create_at(&x86::TestRi { src1: x, imm: k, width, ..Default::default() }, at);
            return self.rw.ssa().op(t).results()[0];
        }
        let rw = &mut *self.rw;
        let cmp = match rhs {
            Ok(k) => rw.create_at(&x86::CmpRr { src1: v, src2: k, width, ..Default::default() }, at),
            Err(k) => rw.create_at(&x86::CmpRi { src1: v, imm: k, width, ..Default::default() }, at),
        };
        rw.ssa().op(cmp).results()[0]
    }

    const EQ: u8 = CC_E;
    const NE: u8 = CC_NE;
    const LO: u8 = CC_B;

    fn rw(&mut self) -> &mut Rewriter<'s, 'a> {
        self.rw
    }

    fn ir(&self) -> &StaticSingleAssignment<'_> {
        self.rw.ssa()
    }

    /// llvm 值 `v` 在寄存器里的值（类型换成虚拟寄存器；`v` 已转换过时取转换后的）
    fn get(&mut self, v: ValueId) -> Option<ValueId> {
        let ctx = self.rw.ctx();
        let c = Class::of(ctx, self.rw.ssa().value(v).ty())?;
        let virt = c.virt(ctx);
        // 转换前已是同一类的寄存器值（物理寄存器的拷贝等）：直接用
        if let Some(cast) = self.rw.ssa().value(v).defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>()
            && let [input] = cast.inputs[..]
            && let (TypeData::Extended { name: a, .. }, TypeData::Extended { name: b, .. }) = (ctx.ty_data(self.rw.ssa().value(input).ty()), ctx.ty_data(virt))
            && a == b
        {
            return Some(input);
        }
        Some(Cast::to(self.rw, v, virt, self.at))
    }

    /// `i128` 值的（低半, 高半）；常量直接装
    fn pair(&mut self, v: ValueId) -> Option<(ValueId, ValueId)> {
        let ctx = self.rw.ctx();
        if !is_wide(ctx, self.rw.ssa().value(v).ty()) {
            return None;
        }
        if let Some(k) = self.const_wide(v) {
            let lo = self.li(k as i64);
            let hi = self.li((k >> 64) as i64);
            return Some((lo, hi));
        }
        let p = self.parts(ctx, v)?;
        Some((p[0], p[1]))
    }

    /// 值 `v` 若是 `i128` 常量（`llvm.mlir.constant`），它的值
    fn const_wide(&self, v: ValueId) -> Option<i128> {
        let ctx = self.rw.ctx();
        let c = self.rw.ssa().value(v).defining::<mlirformat::dialects::llvm::ConstantOp>()?;
        if !is_wide(ctx, c.res) {
            return None;
        }
        if !matches!(ctx.attr_data(c.value), AttrData::Int { .. } | AttrData::WideInt { .. }) {
            return None;
        }
        // 按 128 位读（负数、超出 i128 的无符号写法都按 2^128 回绕）
        Some(ApInt::of_attr(ctx, c.value, ctx.int(128))?.signed())
    }

    fn zero(&mut self) -> ValueId {
        Emit::li(self, 0)
    }

    fn add(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&x86::AddRr { src1: a, src2: b, dst: self.rd(), ..Default::default() })
    }

    /// `a + c`（`c` 任意）：放得进 32 位用 `lea`（不改标志），否则先装常量
    fn add_imm(&mut self, a: ValueId, c: i64) -> ValueId {
        if c == 0 {
            return a;
        }
        if imm32(c) {
            // 32 位的结果用 `lea r32, m`（地址仍按 64 位算，取低 32 位）
            let rd = self.rd();
            return if rd.size == Size::D {
                self.v(&x86::LeaRm { base: Some(a), index: None, addr: at(c), width: x86::OpWidth::W32, dst: rd, ..Default::default() })
            } else {
                self.v(&x86::LeaRm { base: Some(a), index: None, addr: at(c), width: x86::OpWidth::W64, dst: rd, ..Default::default() })
            };
        }
        let k = self.li(c);
        self.add(a, k)
    }

    fn sub(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&x86::SubRr { src1: a, src2: b, dst: self.rd(), ..Default::default() })
    }

    fn and(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&x86::AndRr { src1: a, src2: b, dst: self.rd(), ..Default::default() })
    }

    /// `a & c`（`c` 放得进 32 位）
    fn and_imm(&mut self, a: ValueId, c: u64) -> ValueId {
        self.v(&x86::AndRi { src1: a, imm: c as i64, dst: self.rd(), ..Default::default() })
    }

    fn or(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&x86::OrRr { src1: a, src2: b, dst: self.rd(), ..Default::default() })
    }

    fn xor(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&x86::XorRr { src1: a, src2: b, dst: self.rd(), ..Default::default() })
    }

    fn not(&mut self, a: ValueId) -> ValueId {
        self.v(&x86::NotR { src1: a, dst: self.rd(), ..Default::default() })
    }

    fn neg(&mut self, a: ValueId) -> ValueId {
        self.v(&x86::NegR { src1: a, dst: self.rd(), ..Default::default() })
    }

    fn mul(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let ctx = self.rw.ctx();
        // 一边是装出的常数（32 位有符号放得下）：`imul r, r, imm32`（同 LLVM），常数不占寄存器——kern::ops::div32_const 的
        // 魔数、除数原来各占一个寄存器，环里放不下就溢出到栈、每次 `mov rax, [rsp]` 读回来再乘
        // 常数可能还没选成 `mov r, imm`：还是包着 llvm 常量的 unrealized_conversion_cast（同 aarch64 splat 的 3b3c60702；
        // div32_const 环里 `mov r12, 0x51eb851f; imul r11, r12` 因此没折）
        let konst = |e: &Self, v: ValueId| {
            let ssa = e.rw.ssa();
            let direct = ssa.value(v).defining::<x86::MovRi>().filter(|m| m.old.is_none()).map(|m| m.imm);
            let via_cast = || {
                let c = ssa.value(v).defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>()?;
                let [x] = c.inputs[..] else { return None };
                e.const_int(ctx, x)
            };
            direct.or_else(via_cast).filter(|&k| i32::try_from(k).is_ok())
        };
        let (x, k) = match (konst(self, b), konst(self, a)) {
            (Some(k), _) => (a, Some(k)),
            (None, Some(k)) => (b, Some(k)),
            _ => (a, None),
        };
        if let Some(imm) = k {
            return self.v(&x86::ImulRri { src2: x, imm, width: self.width(), dst: self.rd(), ..Default::default() });
        }
        self.v(&x86::ImulRr { src1: a, src2: b, dst: self.rd(), ..Default::default() })
    }

    /// `mul`（rdx:rax）的 rdx
    fn mulhu(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let rax = self.mv_to(a, self.phys_w(0));
        let (ax, dx) = (self.phys_w(0), self.phys_w(2));
        let m = if W::W32 {
            self.op(&x86::MulR32 { src1: b, eax: rax, eax_out: ax, edx_out: dx, ..Default::default() })
        } else {
            self.op(&x86::MulR64 { src1: b, rax, rax_out: ax, rdx_out: dx, ..Default::default() })
        };
        let h = self.rw.ssa().op(m).results()[1];
        self.mv_to(h, self.rd())
    }

    /// 单操作数 `imul r64`（`rdx:rax ← rax * r`）
    fn mulhs(&mut self, a: ValueId, b: ValueId) -> Option<ValueId> {
        let rax = self.mv_to(a, self.phys_w(0));
        let (ax, dx) = (self.phys_w(0), self.phys_w(2));
        let m = if W::W32 {
            self.op(&x86::ImulR32 { src1: b, eax: rax, eax_out: ax, edx_out: dx, ..Default::default() })
        } else {
            self.op(&x86::ImulR64 { src1: b, rax, rax_out: ax, rdx_out: dx, ..Default::default() })
        };
        let h = self.rw.ssa().op(m).results()[1];
        Some(self.mv_to(h, self.rd()))
    }

    /// `sar hi, 63`（拷贝 `lo` 后右移）
    fn sign_of(&self, hi: ValueId, lo: ValueId) -> bool {
        self.rw.ssa().value(hi).defining::<x86::SarRi>().is_some_and(|s| s.imm == 63 && s.src1 == lo)
    }

    fn mul_add(&mut self, a: ValueId, b: ValueId, c: ValueId) -> ValueId {
        let m = Emit::mul(self, a, b);
        Emit::add(self, c, m)
    }

    fn shl(&mut self, a: ValueId, s: u8) -> ValueId {
        if s == 0 {
            return a;
        }
        self.v(&x86::ShlRi { src1: a, imm: i64::from(s), dst: self.rd(), ..Default::default() })
    }

    fn lshr(&mut self, a: ValueId, s: u8) -> ValueId {
        if s == 0 {
            return a;
        }
        self.v(&x86::ShrRi { src1: a, imm: i64::from(s), dst: self.rd(), ..Default::default() })
    }

    fn ashr(&mut self, a: ValueId, s: u8) -> ValueId {
        if s == 0 {
            return a;
        }
        self.v(&x86::SarRi { src1: a, imm: i64::from(s), dst: self.rd(), ..Default::default() })
    }

    fn shl_var(&mut self, a: ValueId, s: ValueId) -> ValueId {
        Emit::shift_var(self, 0, a, s)
    }

    fn lshr_var(&mut self, a: ValueId, s: ValueId) -> ValueId {
        Emit::shift_var(self, 1, a, s)
    }

    fn ashr_var(&mut self, a: ValueId, s: ValueId) -> ValueId {
        Emit::shift_var(self, 2, a, s)
    }

    /// 低 `w` 位符号扩展到 64 位
    fn sext(&mut self, a: ValueId, w: u32) -> ValueId {
        match w {
            64.. => a,
            8 => self.v(&x86::MovsxRr { src2: a, enc: EncVariant(5), width: x86::OpWidth::W64, dst: XV, ..Default::default() }),
            16 => self.v(&x86::MovsxRr { src2: a, enc: EncVariant(4), width: x86::OpWidth::W64, dst: XV, ..Default::default() }),
            32 => self.v(&x86::MovsxdRr { src1: a, dst: XV, ..Default::default() }),
            _ => {
                let s = (64 - w) as u8;
                let l = self.shl(a, s);
                self.ashr(l, s)
            }
        }
    }

    /// 低 `w` 位零扩展到 64 位
    fn zext(&mut self, a: ValueId, w: u32) -> ValueId {
        let d = Gpr { size: Size::D, num: None };
        match w {
            64.. => a,
            8 => self.v(&x86::MovzxRr { src2: a, enc: EncVariant(3), width: x86::OpWidth::W32, dst: d, ..Default::default() }),
            16 => self.v(&x86::MovzxRr { src2: a, enc: EncVariant(2), width: x86::OpWidth::W32, dst: d, ..Default::default() }),
            32 => self.v(&x86::MovRr { src: a, rd: d, ..Default::default() }),
            1..=31 => self.and_imm(a, (1u64 << w) - 1),
            _ => {
                let s = (64 - w) as u8;
                let l = self.shl(a, s);
                self.lshr(l, s)
            }
        }
    }

    fn clz(&mut self, a: ValueId) -> ValueId {
        super::intr::clz(self, a)
    }

    fn ctz(&mut self, a: ValueId) -> ValueId {
        super::intr::ctz(self, a)
    }

    /// 物理寄存器、窄的通用寄存器拷进 64 位虚拟寄存器
    fn to_virt(&mut self, x: ValueId) -> ValueId {
        let ctx = self.rw.ctx();
        let ty = self.rw.ssa().value(x).ty();
        match (Gpr::from_type(ctx, ty), Vreg::from_type(ctx, ty)) {
            (Ok(g), _) if g.num.is_some() || g.size != Size::Q => self.mv_to(x, XV),
            (_, Ok(r)) if r.num.is_some() => self.fmv_to(x, VV),
            _ => x,
        }
    }

    fn ctz_nonzero(&mut self, a: ValueId) -> ValueId {
        self.v(&x86::BsfRr { src1: a, src2: a, dst: self.rd(), ..Default::default() })
    }

    /// `bswap`；按位翻转再在字节内按 4 / 2 / 1 位对换
    fn reverse(&mut self, a: ValueId, bytes: bool) -> Option<ValueId> {
        use crate::behaviors::swap_bits;
        let mut r = self.v(&x86::BswapR { src1: a, dst: self.rd(), ..Default::default() });
        if !bytes {
            r = swap_bits(self, r, 4, 0x0f0f_0f0f_0f0f_0f0f);
            r = swap_bits(self, r, 2, 0x3333_3333_3333_3333);
            r = swap_bits(self, r, 1, 0x5555_5555_5555_5555);
        }
        Some(r)
    }

    /// `cmp r8 / r16`：条件码按这个宽度算，有符号、无符号都对（同 LLVM 的 `cmpb` / `cmpw`）。16 位的立即数只用放得进 imm8 的：
    /// `66 81 /7 iw` 的长度随前缀变，解码要停顿（LLVM 也避开），那时返回 `None`、走扩展后的 32 位比较
    fn cmp_narrow(&mut self, a: ValueId, b: Result<ValueId, i64>, w: u32) -> Option<ValueId> {
        let width = match w {
            8 => x86::OpWidth::W8,
            16 => x86::OpWidth::W16,
            _ => return None,
        };
        match b {
            Ok(b) => Some(self.v(&x86::CmpRr { src1: a, src2: b, width: Some(width), ..Default::default() })),
            Err(k) if w == 8 || i8::try_from(k).is_ok() => Some(self.v(&x86::CmpRi { src1: a, imm: k, width: Some(width), ..Default::default() })),
            Err(_) => None,
        }
    }

    /// `cmp a, b`，返回标志
    fn cmp(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.v(&x86::CmpRr { src1: a, src2: b, width: Some(self.width()), ..Default::default() })
    }

    /// `test a, a`
    fn test(&mut self, a: ValueId) -> ValueId {
        self.v(&x86::TestRr { src1: a, src2: a, width: Some(self.width()), ..Default::default() })
    }

    fn arith_flags(&mut self, a: ValueId, b: Result<ValueId, i64>, sub: bool) -> Option<(ValueId, ValueId)> {
        let dst = self.rd();
        let v = match (b, sub) {
            (Ok(src2), false) => self.v(&x86::AddRr { src1: a, src2, dst, ..Default::default() }),
            (Ok(src2), true) => self.v(&x86::SubRr { src1: a, src2, dst, ..Default::default() }),
            (Err(imm), false) => self.v(&x86::AddRi { src1: a, imm, dst, ..Default::default() }),
            (Err(imm), true) => self.v(&x86::SubRi { src1: a, imm, dst, ..Default::default() }),
        };
        let ssa = self.rw.ssa();
        Some((v, ssa.op(ssa.value(v).defining_op()?).results()[1]))
    }

    /// OF；无符号是 CF
    fn overflow_cc(signed: bool, _: bool) -> Option<u8> {
        Some(if signed { CC_O } else { CC_B })
    }

    /// 条件成立为 1，否则 0（`setcc` 写进清零的寄存器的低 8 位，再按 64 位读出）
    fn setcc(&mut self, flags: ValueId, cond: u8) -> ValueId {
        let z = self.li(0);
        let b = Gpr { size: Size::B, num: None };
        let s = match cond {
            0 => self.v(&x86::SetoR { src1: z, flags, dst: b, ..Default::default() }),
            1 => self.v(&x86::SetnoR { src1: z, flags, dst: b, ..Default::default() }),
            2 => self.v(&x86::SetbR { src1: z, flags, dst: b, ..Default::default() }),
            3 => self.v(&x86::SetaeR { src1: z, flags, dst: b, ..Default::default() }),
            4 => self.v(&x86::SeteR { src1: z, flags, dst: b, ..Default::default() }),
            5 => self.v(&x86::SetneR { src1: z, flags, dst: b, ..Default::default() }),
            6 => self.v(&x86::SetbeR { src1: z, flags, dst: b, ..Default::default() }),
            7 => self.v(&x86::SetaR { src1: z, flags, dst: b, ..Default::default() }),
            8 => self.v(&x86::SetsR { src1: z, flags, dst: b, ..Default::default() }),
            9 => self.v(&x86::SetnsR { src1: z, flags, dst: b, ..Default::default() }),
            10 => self.v(&x86::SetpR { src1: z, flags, dst: b, ..Default::default() }),
            11 => self.v(&x86::SetnpR { src1: z, flags, dst: b, ..Default::default() }),
            12 => self.v(&x86::SetlR { src1: z, flags, dst: b, ..Default::default() }),
            13 => self.v(&x86::SetgeR { src1: z, flags, dst: b, ..Default::default() }),
            14 => self.v(&x86::SetleR { src1: z, flags, dst: b, ..Default::default() }),
            _ => self.v(&x86::SetgR { src1: z, flags, dst: b, ..Default::default() }),
        };
        self.mv_to(s, XV)
    }

    /// 条件成立取 `t`，否则 `f`（`cmovcc`）
    fn select(&mut self, flags: ValueId, cond: u8, t: ValueId, f: ValueId) -> ValueId {
        let (src1, src2) = (f, t);
        let e = Default::default();
        match cond {
            0 => self.v(&x86::CmovoRr { src1, src2, flags, enc: e, dst: self.rd(), ..Default::default() }),
            1 => self.v(&x86::CmovnoRr { src1, src2, flags, enc: e, dst: self.rd(), ..Default::default() }),
            2 => self.v(&x86::CmovbRr { src1, src2, flags, enc: e, dst: self.rd(), ..Default::default() }),
            3 => self.v(&x86::CmovaeRr { src1, src2, flags, enc: e, dst: self.rd(), ..Default::default() }),
            4 => self.v(&x86::CmoveRr { src1, src2, flags, enc: e, dst: self.rd(), ..Default::default() }),
            5 => self.v(&x86::CmovneRr { src1, src2, flags, enc: e, dst: self.rd(), ..Default::default() }),
            6 => self.v(&x86::CmovbeRr { src1, src2, flags, enc: e, dst: self.rd(), ..Default::default() }),
            7 => self.v(&x86::CmovaRr { src1, src2, flags, enc: e, dst: self.rd(), ..Default::default() }),
            8 => self.v(&x86::CmovsRr { src1, src2, flags, enc: e, dst: self.rd(), ..Default::default() }),
            9 => self.v(&x86::CmovnsRr { src1, src2, flags, enc: e, dst: self.rd(), ..Default::default() }),
            10 => self.v(&x86::CmovpRr { src1, src2, flags, enc: e, dst: self.rd(), ..Default::default() }),
            11 => self.v(&x86::CmovnpRr { src1, src2, flags, enc: e, dst: self.rd(), ..Default::default() }),
            12 => self.v(&x86::CmovlRr { src1, src2, flags, enc: e, dst: self.rd(), ..Default::default() }),
            13 => self.v(&x86::CmovgeRr { src1, src2, flags, enc: e, dst: self.rd(), ..Default::default() }),
            14 => self.v(&x86::CmovleRr { src1, src2, flags, enc: e, dst: self.rd(), ..Default::default() }),
            _ => self.v(&x86::CmovgRr { src1, src2, flags, enc: e, dst: self.rd(), ..Default::default() }),
        }
    }

    fn cc(p: ICmpPredicate) -> u8 {
        match p {
            ICmpPredicate::Eq => CC_E,
            ICmpPredicate::Ne => CC_NE,
            ICmpPredicate::Uge => CC_AE,
            ICmpPredicate::Ult => CC_B,
            ICmpPredicate::Ugt => CC_A,
            ICmpPredicate::Ule => CC_BE,
            ICmpPredicate::Sge => CC_GE,
            ICmpPredicate::Slt => CC_L,
            ICmpPredicate::Sgt => CC_G,
            ICmpPredicate::Sle => CC_LE,
        }
    }

    type MemKind = Class;
    type Addr = (ValueId, x86::Addr);

    fn atomic_fence(&mut self, o: mlirformat::dialects::llvm::AtomicOrdering) {
        let _ = o;
        self.op(&x86::Mfence::default());
    }

    fn rmw_supported(bin: mlirformat::dialects::llvm::AtomicBinOp) -> bool {
        use mlirformat::dialects::llvm::AtomicBinOp as B;
        matches!(bin, B::Xchg | B::Add | B::Sub)
    }

    fn atomic_rmw(&mut self, op: OpId, r: &mlirformat::dialects::llvm::AtomicRMWOp) -> bool {
        super::atomic::atomic_rmw(&mut *self.rw, op, r)
    }

    fn cmpxchg(&mut self, op: OpId, r: &mlirformat::dialects::llvm::AtomicCmpXchgOp) -> bool {
        super::atomic::cmpxchg(&mut *self.rw, op, r)
    }

    fn mem_kind(ctx: &Context, t: Ty, _load: bool) -> Option<Class> {
        super::mem::mem_kind(ctx, t)
    }

    fn symbol_addr(&mut self, name: &str) -> ValueId {
        self.addr_of(name)
    }

    /// 线程局部量的地址由 `threadlocal.address` 那条规则生成（TLS 序列，见 tls.rs）
    fn addr_of_skip(&self, op: OpId) -> bool {
        let ssa = self.rw.ssa();
        let uses = ssa.value(ssa.op(op).results()[0]).uses();
        !uses.is_empty() && uses.iter().all(|u| ssa.op(u.op).is::<mlirformat::dialects::llvm::ThreadlocalAddressOp>())
    }

    fn word_kind() -> Class {
        Class::X(64)
    }

    fn addr(&mut self, p: ValueId, _k: Class) -> (ValueId, x86::Addr) {
        super::mem::address(&self.full(), p)
    }

    fn addr_imm(&mut self, p: ValueId, off: i32) -> (ValueId, x86::Addr) {
        (p, at(off.into()))
    }

    fn load_sext_only(&self, op: OpId) -> bool {
        super::mem::only_sext(self.rw, op)
    }

    fn load(&mut self, k: Class, a: &(ValueId, x86::Addr), sext: bool) -> ValueId {
        super::mem::mem_load(&mut self.full(), k, a.clone(), sext)
    }

    fn store(&mut self, k: Class, a: &(ValueId, x86::Addr), v: ValueId) {
        super::mem::mem_store(&mut self.full(), k, a.clone(), v);
    }

    fn mem_fence(&mut self, o: Option<mlirformat::dialects::llvm::AtomicOrdering>, _scope: Option<Attr>, load: bool, after: bool) {
        super::mem::mem_fence(&mut self.full(), o, load, after);
    }

    fn funnel(&mut self, f: &crate::behaviors::Funnel) -> Option<ValueId> {
        self.funnel_fast(f)
    }

    fn libcall(&mut self, name: String, args: &[ValueId], rets: &[Ret]) -> Option<Vec<ValueId>> {
        let ctx = self.rw.ctx();
        let rets: Vec<Class> = rets.iter().map(|r| match r {
            Ret::X64 => Class::X(64),
            Ret::F32 => Class::F32,
            Ret::F64 => Class::F64,
        }).collect();
        emit_call(ctx, &mut self.full(), Ok(name), args, &[], None, &rets)
    }

    /// llvm 值 `v` 若是整数常量，按其位宽规范化后的值

    /// `mov rd, imm`
    fn li(&mut self, v: i64) -> ValueId {
        self.v(&x86::MovRi { imm: if W::W32 { i64::from(v as i32) } else { v }, rd: self.rd(), ..Default::default() })
    }

    fn or_imm(&mut self, a: ValueId, c: i64) -> ValueId {
        self.v(&x86::OrRi { src1: a, imm: c, dst: self.rd(), ..Default::default() })
    }

    fn xor_imm(&mut self, a: ValueId, c: i64) -> ValueId {
        self.v(&x86::XorRi { src1: a, imm: c, dst: self.rd(), ..Default::default() })
    }

    /// `cmp a, c`（`c` 放得进 32 位）
    fn cmp_imm(&mut self, a: ValueId, c: i64) -> ValueId {
        if c == 0
            && let Some((x, k)) = and_only_for_flags(self.rw.ssa(), a)
        {
            return self.v(&x86::TestRi { src1: x, imm: k, width: Some(self.width()), ..Default::default() });
        }
        self.v(&x86::CmpRi { src1: a, imm: c, width: Some(self.width()), ..Default::default() })
    }


    /// `sub x, d` / `add x, -d` / `lea [x - d]`（64 位）
    fn minus_imm(&self, v: ValueId) -> Option<(ValueId, i64)> {
        let val = self.rw.ssa().value(v);
        let q = |g: &Gpr| g.size == Size::Q;
        if let Some(s) = val.defining::<x86::SubRi>().filter(|s| q(&s.dst) && s.imm > 0) {
            return Some((s.src1, s.imm));
        }
        if let Some(a) = val.defining::<x86::AddRi>().filter(|a| q(&a.dst) && a.imm < 0) {
            return Some((a.src1, -a.imm));
        }
        let l = val.defining::<x86::LeaRm>().filter(|l| l.width == x86::OpWidth::W64 && l.index.is_none() && l.src1.is_none())?;
        match l.addr.disp {
            x86::Disp::Imm(k) if k < 0 && !l.addr.rip => Some((l.base?, -k)),
            _ => None,
        }
    }

    fn width_of(ctx: &Context, t: Ty) -> Option<u32> {
        Class::of(ctx, t).and_then(Class::width)
    }


    fn layout_ty(ctx: &Context, t: Ty) -> Option<LlvmTy> {
        LlvmTy::of(ctx, t)
    }

    /// `lea [acc + v·s]`（s = 1 / 2 / 4 / 8），否则乘了再加
    fn gep_index(&mut self, acc: ValueId, v: ValueId, scale: i64) -> Option<ValueId> {
        let ctx = self.rw.ctx();
        let x = self.get(v)?;
        let x = match Self::width_of(ctx, self.rw.ssa().value(v).ty()) {
            Some(w) if w < 64 => self.sext(x, w),
            _ => x,
        };
        // 基址是 `lea [b + k]`（常量偏移，可能在环外：LICM 把 `gep table, k` 提出去了）：把偏移折进这条下标 lea，
        // `lea [b + s*x + k]`，只让 b 活着（同 LLVM CodeGenPrepare 把地址计算下沉到用处、选指令折进寻址）。
        // crc32fast update_fast_16 的 16 张表基址原来全提到环外、16 个值跨环活着，溢出 + 环里每次重载
        if let 1 | 2 | 4 | 8 = scale
            && let Some(l) = self.rw.ssa().value(acc).defining::<x86::LeaRm>()
            && let (Some(b), None, Disp::Imm(k)) = (l.base, l.index, &l.addr.disp)
            && !l.addr.rip
            && l.width == x86::OpWidth::W64
            && l.dst.num.is_none()
            && l.src1.is_none()
            // b 是物理寄存器（rsp：帧对象的地址 `lea [rsp + k]`）时不折：分配器的帧改写只认不带变址的 sp lea
            && Gpr::from_type(ctx, self.rw.ssa().value(b).ty()).is_ok_and(|g| g.num.is_none())
        {
            let k = *k;
            return Some(self.v(&x86::LeaRm { base: Some(b), index: Some(x), addr: Addr { scale: scale as u8, ..at(k) }, width: x86::OpWidth::W64, dst: XV, ..Default::default() }));
        }
        Some(match scale {
            1 | 2 | 4 | 8 => self.add_scaled(acc, x, scale as u8),
            s => {
                let k = self.li(s);
                let z = self.mul(x, k);
                self.add(acc, z)
            }
        })
    }

    fn imm_arith(k: i64) -> bool {
        imm32(k)
    }

    fn imm_logic(k: i64) -> bool {
        imm32(k)
    }

    /// 被除数拷进 `rax`，有符号的 `cqo` 扩展进 `rdx`、无符号的 `rdx` 清零，`idiv` / `div` 后商在 `rax`、余数在 `rdx`
    fn divrem(&mut self, signed: bool, rem: bool, a: ValueId, b: ValueId) -> ValueId {
        let ctx = self.rw.ctx();
        let (ax, dx) = (self.phys_w(0), self.phys_w(2));
        let rax = self.mv_to(a, ax);
        let (rax, rdx) = if signed {
            let c = if W::W32 {
                self.op(&x86::Cdq { eax: rax, eax_out: ax, edx_out: dx, ..Default::default() })
            } else {
                self.op(&x86::Cqo { rax, rax_out: ax, rdx_out: dx, ..Default::default() })
            };
            (self.rw.ssa().op(c).results()[0], self.rw.ssa().op(c).results()[1])
        } else {
            (rax, self.li_to(0, 2))
        };
        let d = match (signed, W::W32) {
            (true, true) => self.op(&x86::IdivR { src1: b, rax, rdx: Some(rdx), width: x86::OpWidth::W32, rax_out: ax, rdx_out: Some(dx.ty(ctx)), ..Default::default() }),
            (false, true) => self.op(&x86::DivR { src1: b, rax, rdx: Some(rdx), width: x86::OpWidth::W32, rax_out: ax, rdx_out: Some(dx.ty(ctx)), ..Default::default() }),
            (true, false) => self.op(&x86::IdivR { src1: b, rax, rdx: Some(rdx), width: x86::OpWidth::W64, rax_out: ax, rdx_out: Some(dx.ty(ctx)), ..Default::default() }),
            (false, false) => self.op(&x86::DivR { src1: b, rax, rdx: Some(rdx), width: x86::OpWidth::W64, rax_out: ax, rdx_out: Some(dx.ty(ctx)), ..Default::default() }),
        };
        let v = self.rw.ssa().op(d).results()[usize::from(rem)];
        self.mv_to(v, self.rd())
    }
}

/// `v` 由 `and r, imm` 算出、只给这一次与 0 的比较用：返回（`r`，`imm`）。这时选 `test r, imm`（同 LLVM 的 TEST 折叠）：
/// 标志与 `cmp (r & imm), 0` 一样（ZF / SF / PF 按结果，CF = OF = 0），`and` 两地址会破坏 `r`、`r` 之后还要用就得先拷
/// 一份（kern::ops::minmax 环里奇偶测试 `mov x3, %v; and x3, 1; cmp x3, 0`），`test` 不写寄存器
fn and_only_for_flags(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<(ValueId, i64)> {
    let a = ssa.value(v).defining::<x86::AndRi>()?;
    let d = ssa.value(v).defining_op()?;
    if ssa.value(v).uses().len() != 1 || ssa.op(d).results().iter().skip(1).any(|&f| ssa.value(f).has_uses()) {
        return None;
    }
    Some((a.src1, a.imm))
}
