//! `Aarch64RegAlloc`：aarch64 方言（A64，AAPCS64）的寄存器分配与栈帧，跑在 [`LlvmToAarch64`](crate::LlvmToAarch64) 之后。
//! 步骤见 `regalloc.rs`（分配交给 unoalloc）；这里是 aarch64 的寄存器表、op 角色与发射：
//!
//! - 通用寄存器：调用者保存的 `x0`–`x13`、`x15`–`x17`、`x30`（返回地址）先用，被调用者保存的 `x19`–`x28`
//!   （不作帧指针时还有 `x29`）；保留不分配：`x18`（平台寄存器；Linux 上可经 [`Aarch64RegAlloc::use_x18`] 分配）、作帧指针时的 `x29`、编号 31（sp / 零寄存器）。
//! - 浮点寄存器：调用者保存的 `v0`–`v7`、`v16`–`v31` 先用，被调用者保存的 `v8`–`v15`（只保存低 64 位，正合 `d`）。
//! - 编号 31：入口块里第一个 `!aarch64.x<31>` 参数是进入时的 sp，其余是零寄存器（选指令保证这个次序），都不参与分配。
//! - 拷贝是 `add rd, rn, #0`（也能读写 sp）与 `fmov`；`movk` / `bfm` 的结果复用第 0 个 operand；
//!   调用是 `bl` / `blr`，返回是 `ret`；跳转经 `b` / 落空 / `b.cond` / `cbz` / `cbnz`（落空是第 1 个后继）。
//! - 栈槽 8 字节，`ldr` / `str` 的偏移放不进缩放的 12 位时用 `x14` 现算地址。

use mlirformat::Reg;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{BlockId, OpId, RegionId, Ty, ValueId, Context};
use mlirformat::dialects::aarch64::{self, DataKind, DataReg, FloatReg, FpSize, Fpr, Gpr, Lo12};
use mlircontext::StaticSingleAssignment;
use unoalloc::{Bits, RegClass};

use crate::behaviors::{MachineOp, Roles};
use super::pre_regalloc::PreRegAllocStep;
use super::regalloc::{ClassRegs, Config, Cursor, Cx, Isa, RegFile, Tuple, TupleOp};
use super::target_pass::{DeadSlotElimStep, Step};
use crate::{Pass, PassCx, PassError};

/// aarch64 的寄存器分配与栈帧，连同分配前的优化与删死的写栈槽；拆开的见 [`RegAllocOnly`](crate::RegAllocOnly)
pub struct Aarch64RegAlloc {
    fast: bool,
    unwind: bool,
    x18: bool,
}

impl Default for Aarch64RegAlloc {
    fn default() -> Self {
        Self::new()
    }
}

impl Aarch64RegAlloc {
    pub fn new() -> Self {
        Self { fast: false, unwind: false, x18: false }
    }

    /// 用 unoalloc 的 Fastalloc（O0：编译快、产物差些）；缺省用 Ion（O1 及以上）
    pub fn fast(mut self, on: bool) -> Self {
        self.fast = on;
        self
    }

    /// 出展开信息：序言之后放上调用帧信息（`aarch64.cfi`，目标文件写进 `.eh_frame`）；缺省不出
    pub fn unwind_tables(mut self, on: bool) -> Self {
        self.unwind = on;
        self
    }

    /// x18 当普通的调用者保存寄存器分配（同 LLVM：平台寄存器只在 Darwin / Windows / Android 等保留，Linux 上照常分配）
    pub fn use_x18(mut self, on: bool) -> Self {
        self.x18 = on;
        self
    }
}

impl Config for Aarch64RegAlloc {
    type Isa = Aarch64;

    fn isa(&self) -> Aarch64 {
        Aarch64::new().unwind(self.unwind).x18(self.x18)
    }

    fn is_fast(&self) -> bool {
        self.fast
    }
}

impl<E: Executor + Sync> Pass<E> for Aarch64RegAlloc {
    fn name(&self) -> &str {
        "aarch64-regalloc"
    }

    /// 逐函数分配，函数间互不依赖：与前面的调度合成一组，按函数并行
    fn per_function(&self) -> bool {
        true
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        // 死写在这里先删一次：跨调用的（溢出后读回改成重算的常量）这时就能删；aarch64-post-ra 再删它前面几步新产生的，
        // 记在函数上的出参区也由它用完后删
        PreRegAllocStep::run((exec, cx), ssa, op, self)
            .and_then(|()| self.allocate((exec, cx), ssa, op))
            .and_then(|()| DeadSlotElimStep::run((exec, cx), ssa, op, self))
            .map_err(|e| PassError::new(Pass::<E>::name(self), e))
    }
}

/// 值的寄存器：类与物理编号（`None` 为虚拟）
pub(super) fn reg_of(ctx: &Context, t: Ty) -> Option<(RegClass, Option<u8>)> {
    // 寄存器元组 `!aarch64.v<N>x<排列>`：N 个连号向量寄存器是第 N 类（Q2 / Q3 / Q4，见 [`Aarch64::tuples`]）
    if let Ok(l) = <aarch64::VRegList as mlirformat::Reg>::from_type(ctx, t) {
        return Some((RegClass::new(l.n), l.num));
    }
    if let Ok(g) = Gpr::from_type(ctx, t) {
        return Some((RegClass::Int, g.num));
    }
    Fpr::from_type(ctx, t).ok().map(|f| (RegClass::Float, f.num))
}

/// 大偏移现算地址用的寄存器
const ADDR: u8 = 14;

/// 基址是 `sp` 时的立即数偏移
fn imm_at(rn: ValueId, offset: &Lo12, sp: ValueId) -> Option<i64> {
    match offset {
        Lo12::Imm(k) if rn == sp => Some(*k),
        _ => None,
    }
}

/// 寄存器 `rd` 放常量 `v`（`movz` + `movk`）
fn li(cx: &mut Cx<'_, '_>, c: &mut Cursor, v: i64, rd: u8) -> ValueId {
    let u = v as u64;
    let rd = Gpr::x(rd);
    let mut r = cx.val(c, &aarch64::Movz { rd, imm16: u as u16, hw: 0, ..Default::default() });
    for hw in 1..4u8 {
        let h = (u >> (16 * hw)) as u16;
        if h != 0 {
            r = cx.val(c, &aarch64::Movk { rd_in: r, rd, imm16: h, hw, ..Default::default() });
        }
    }
    r
}

/// 浮点 / 通用寄存器值的访存种类
fn kind_of(ctx: &Context, t: Ty) -> DataKind {
    if let Ok(g) = Gpr::from_type(ctx, t) {
        return if g.wide { DataKind::X } else { DataKind::W };
    }
    match Fpr::from_type(ctx, t) {
        Ok(f) => DataKind::Fp(f.size),
        Err(()) => DataKind::X,
    }
}

/// aarch64 的发射与 op 角色表
pub(super) struct Aarch64 {
    roles: Roles,
    /// 出调用帧信息（[`Aarch64RegAlloc::unwind_tables`]）
    unwind: bool,
    /// x18 可分配（[`Aarch64RegAlloc::use_x18`]）
    x18: bool,
}

/// aarch64 机器 op 的事实表（分配后的机器层 pass 用）
pub(super) fn roles() -> Roles {
    Aarch64::new().roles
}

impl Aarch64 {
    fn new() -> Self {
        let mut roles = Roles::default();
        roles.add::<aarch64::AddImm>().add::<aarch64::SubImm>().add::<aarch64::Fmov>().add::<aarch64::Movz>().add::<aarch64::Movn>().add::<aarch64::Movk>().add::<aarch64::Bfm>();
        // 加宽乘加：累加值与结果同一个寄存器
        roles.add::<aarch64::UmlalV8b>().add::<aarch64::Umlal2V16b>().add::<aarch64::UmlalV4h>().add::<aarch64::Umlal2V8h>().add::<aarch64::UmlalV2s>().add::<aarch64::Umlal2V4s>().add::<aarch64::SmlalV8b>().add::<aarch64::Smlal2V16b>().add::<aarch64::SmlalV4h>().add::<aarch64::Smlal2V8h>().add::<aarch64::SmlalV2s>().add::<aarch64::Smlal2V4s>();
        roles.add::<aarch64::MlaV>().add::<aarch64::MlsV>();
        // 移位累加：累加值与结果同一个寄存器
        roles.add::<aarch64::Fcvtn2V4s>();
        roles.add::<aarch64::UsraV16b>().add::<aarch64::UsraV8h>().add::<aarch64::UsraV4s>().add::<aarch64::UsraV2d>().add::<aarch64::SsraV16b>().add::<aarch64::SsraV8h>().add::<aarch64::SsraV4s>().add::<aarch64::SsraV2d>();
        // 后变址：回写的基址与基址同一个寄存器
        roles.add::<aarch64::LdrPost>().add::<aarch64::LdrbPost>().add::<aarch64::LdrhPost>().add::<aarch64::LdrsbWPost>().add::<aarch64::LdrsbXPost>().add::<aarch64::LdrshWPost>().add::<aarch64::LdrshXPost>().add::<aarch64::LdrswPost>().add::<aarch64::StrPost>();
        roles.add::<aarch64::InsGprB>().add::<aarch64::InsLaneB>().add::<aarch64::InsGprH>().add::<aarch64::InsLaneH>().add::<aarch64::InsGprS>().add::<aarch64::InsLaneS>().add::<aarch64::InsGprD>().add::<aarch64::InsLaneD>();
        roles.add::<aarch64::Bl>().add::<aarch64::Blr>().add::<aarch64::Ret>().add::<aarch64::TailB>().add::<aarch64::TailBr>().add::<aarch64::Invoke>();
        roles.add::<aarch64::BCond>().add::<aarch64::Cbz>().add::<aarch64::Cbnz>().add::<aarch64::Fallthrough>();
        roles.add::<aarch64::Tbz>().add::<aarch64::Tbnz>();
        roles.add::<aarch64::OrrV>();
        roles.add::<aarch64::AddsImm>().add::<aarch64::SubsImm>().add::<aarch64::AddShift>().add::<aarch64::SubShift>().add::<aarch64::AddsShift>().add::<aarch64::SubsShift>().add::<aarch64::AddExt>().add::<aarch64::SubExt>();
        roles.add::<aarch64::AndImm>().add::<aarch64::OrrImm>().add::<aarch64::EorImm>().add::<aarch64::AndsImm>().add::<aarch64::AndShift>().add::<aarch64::OrrShift>().add::<aarch64::EorShift>().add::<aarch64::AndsShift>();
        roles.add::<aarch64::BicShift>().add::<aarch64::OrnShift>().add::<aarch64::EonShift>().add::<aarch64::Ubfm>().add::<aarch64::Sbfm>().add::<aarch64::Extr>().add::<aarch64::Madd>().add::<aarch64::Msub>();
        roles.add::<aarch64::Smaddl>().add::<aarch64::Umaddl>().add::<aarch64::Smulh>().add::<aarch64::Umulh>().add::<aarch64::Sdiv>().add::<aarch64::Udiv>().add::<aarch64::Lslv>().add::<aarch64::Lsrv>();
        roles.add::<aarch64::Adc>().add::<aarch64::Sbc>();
        roles.add::<aarch64::Asrv>().add::<aarch64::Rorv>().add::<aarch64::Csel>().add::<aarch64::Csinc>().add::<aarch64::Csinv>().add::<aarch64::Csneg>().add::<aarch64::Clz>().add::<aarch64::Rbit>();
        roles.add::<aarch64::Rev>().add::<aarch64::Rev16>().add::<aarch64::Rev32>().add::<aarch64::LdrReg>().add::<aarch64::LdrbReg>().add::<aarch64::LdrhReg>().add::<aarch64::LdrsbReg>().add::<aarch64::LdrshReg>();
        roles.add::<aarch64::LdrswReg>().add::<aarch64::StrReg>().add::<aarch64::StrbReg>().add::<aarch64::StrhReg>().add::<aarch64::CcmpImm>().add::<aarch64::CcmpReg>().add::<aarch64::CcmnImm>().add::<aarch64::CcmnReg>();
        roles.add::<aarch64::Ldr>().add::<aarch64::Ldrb>().add::<aarch64::Ldrh>().add::<aarch64::Ldrsb>().add::<aarch64::Ldrsh>().add::<aarch64::Ldrsw>().add::<aarch64::Str>().add::<aarch64::Strb>().add::<aarch64::Strh>();
        roles.add::<aarch64::Ldar>().add::<aarch64::LdarB>().add::<aarch64::StlrB>().add::<aarch64::LdarH>().add::<aarch64::StlrH>().add::<aarch64::LdarW>().add::<aarch64::StlrW>().add::<aarch64::Stlr>();
        Self { roles, unwind: false, x18: false }
    }

    /// 出调用帧信息
    const fn unwind(mut self, on: bool) -> Self {
        self.unwind = on;
        self
    }

    /// x18 可分配
    const fn x18(mut self, on: bool) -> Self {
        self.x18 = on;
        self
    }

    /// 访问 `size` 字节、偏移 `off` 的（基址, 偏移）：放不进缩放的 12 位时用 `x14` 现算
    fn addr(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, base: ValueId, off: i64, size: i64) -> (ValueId, i64) {
        if off >= 0 && off % size == 0 && off / size < 4096 {
            return (base, off);
        }
        (self.add_const(cx, c, base, off, ADDR), 0)
    }
}

/// `add rd, rn, #0` 是拷贝；立即数是相对 sp 的偏移
/// 普通整数运算、比较、位域、条件选择与单个寄存器的读写：operand 寄存器可任意换（分配后的复制传播只改这类 op）
impl<'a> MachineOp<'a> for aarch64::AddsImm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::SubsImm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::AddShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::SubShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::AddsShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::SubsShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::AddExt {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::SubExt {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::AndImm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::OrrImm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::EorImm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::AndsImm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::AndShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::OrrShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::EorShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::AndsShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::BicShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::OrnShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::EonShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Ubfm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Sbfm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Extr {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Madd {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Msub {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Smaddl {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Umaddl {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Smulh {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Umulh {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Sdiv {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Udiv {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Lslv {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Lsrv {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Asrv {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Rorv {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Csel {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Csinc {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Adc {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Sbc {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Csinv {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Csneg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Clz {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Rbit {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Rev {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Rev16 {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Rev32 {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::LdrReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::LdrbReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::LdrhReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::LdrsbReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::LdrshReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::LdrswReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::StrReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::StrbReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::StrhReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::CcmpImm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::CcmpReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::CcmnImm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::CcmnReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::AddImm {
    fn plain_operands() -> bool {
        true
    }

    const COPY_SRC: Option<fn(&Self) -> Option<ValueId>> = Some(|op| (op.imm == Lo12::Imm(0) && !op.lsl12).then_some(op.rn));

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        let Lo12::Imm(k) = self.imm else { return None };
        (self.rn == sp).then_some(if self.lsl12 { k << 12 } else { k })
    }

    const ADDS_CONST: Option<fn(&Self) -> bool> = Some(|op| matches!(op.imm, Lo12::Imm(_)));
}

impl<'a> MachineOp<'a> for aarch64::SubImm {
    fn plain_operands() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        let k = i64::from(self.imm12);
        (self.rn == sp).then_some(-(if self.lsl12 { k << 12 } else { k }))
    }

    const ADDS_CONST: Option<fn(&Self) -> bool> = Some(|_| true);
}

/// `orr vd.16b, vn.16b, vn.16b`（`mov vd.16b, vn.16b`）是拷贝
impl<'a> MachineOp<'a> for aarch64::OrrV {
    const COPY_SRC: Option<fn(&Self) -> Option<ValueId>> = Some(|op| (op.rn == op.rm && op.rd.q).then_some(op.rn));
}

impl<'a> MachineOp<'a> for aarch64::Fmov {
    const COPY_SRC: Option<fn(&Self) -> Option<ValueId>> = Some(|op| Some(op.rn));
}

/// 常量：可在用处重做
impl<'a> MachineOp<'a> for aarch64::Movz {
    const REMAT: Option<fn(&Self) -> bool> = Some(|_| true);
}

impl<'a> MachineOp<'a> for aarch64::Movn {
    const REMAT: Option<fn(&Self) -> bool> = Some(|_| true);
}

/// 读改写：结果与第 0 个 operand 同一个寄存器；接在常量后面也是常量
impl<'a> MachineOp<'a> for aarch64::Movk {
    fn tied() -> Option<usize> {
        Some(0)
    }

    const REMAT: Option<fn(&Self) -> bool> = Some(|_| true);
}

impl<'a> MachineOp<'a> for aarch64::Bfm {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::UmlalV8b {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::Umlal2V16b {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::UmlalV4h {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::Umlal2V8h {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 换一道（INS）：结果与原向量（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::InsGprB {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 换一道（INS）：结果与原向量（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::InsLaneB {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 后变址取数：回写的基址（第 1 个结果）与基址（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::LdrPost {
    fn tied_def() -> Option<(usize, usize)> {
        Some((1, 0))
    }
}

/// 后变址取数：回写的基址（第 1 个结果）与基址（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::LdrbPost {
    fn tied_def() -> Option<(usize, usize)> {
        Some((1, 0))
    }
}

/// 后变址取数：回写的基址（第 1 个结果）与基址（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::LdrhPost {
    fn tied_def() -> Option<(usize, usize)> {
        Some((1, 0))
    }
}

/// 后变址取数：回写的基址（第 1 个结果）与基址（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::LdrsbWPost {
    fn tied_def() -> Option<(usize, usize)> {
        Some((1, 0))
    }
}

/// 后变址取数：回写的基址（第 1 个结果）与基址（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::LdrsbXPost {
    fn tied_def() -> Option<(usize, usize)> {
        Some((1, 0))
    }
}

/// 后变址取数：回写的基址（第 1 个结果）与基址（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::LdrshWPost {
    fn tied_def() -> Option<(usize, usize)> {
        Some((1, 0))
    }
}

/// 后变址取数：回写的基址（第 1 个结果）与基址（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::LdrshXPost {
    fn tied_def() -> Option<(usize, usize)> {
        Some((1, 0))
    }
}

/// 后变址取数：回写的基址（第 1 个结果）与基址（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::LdrswPost {
    fn tied_def() -> Option<(usize, usize)> {
        Some((1, 0))
    }
}

/// 后变址存数：回写的基址（唯一的结果）与基址（第 1 个 operand，第 0 个是存的值）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::StrPost {
    fn tied() -> Option<usize> {
        Some(1)
    }
}

/// 换一道（INS）：结果与原向量（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::InsGprH {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 换一道（INS）：结果与原向量（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::InsLaneH {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 换一道（INS）：结果与原向量（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::InsGprS {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 换一道（INS）：结果与原向量（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::InsLaneS {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 换一道（INS）：结果与原向量（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::InsGprD {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 换一道（INS）：结果与原向量（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::InsLaneD {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 移位累加（向量）：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::UsraV16b {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 移位累加（向量）：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::UsraV8h {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 写高半（向量）：结果与低半（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::Fcvtn2V4s {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 移位累加（向量）：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::UsraV4s {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 移位累加（向量）：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::UsraV2d {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 移位累加（向量）：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::SsraV16b {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 移位累加（向量）：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::SsraV8h {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 移位累加（向量）：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::SsraV4s {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 移位累加（向量）：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::SsraV2d {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 乘加 / 乘减（向量）：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::MlaV {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 见 [`aarch64::MlaV`]
impl<'a> MachineOp<'a> for aarch64::MlsV {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::UmlalV2s {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::Umlal2V4s {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::SmlalV8b {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::Smlal2V16b {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::SmlalV4h {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::Smlal2V8h {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::SmlalV2s {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::Smlal2V4s {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

impl<'a> MachineOp<'a> for aarch64::Bl {
    fn is_call() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Blr {
    fn is_call() -> bool {
        true
    }
}

/// 调用并终结本块：正常返回落空到第 0 个后继
impl<'a> MachineOp<'a> for aarch64::Invoke {
    fn is_call() -> bool {
        true
    }

    fn fall() -> Option<usize> {
        Some(0)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ret {
    fn is_ret() -> bool {
        true
    }
}

/// 尾跳转：选指令给的（保证的尾调用）隐式读第一个就是 x30
impl<'a> MachineOp<'a> for aarch64::TailB {
    fn is_ret() -> bool {
        true
    }

    fn jumps_away() -> bool {
        true
    }
}

/// 第 0 个 operand 是跳转地址
impl<'a> MachineOp<'a> for aarch64::TailBr {
    fn is_ret() -> bool {
        true
    }

    fn ra_operand() -> usize {
        1
    }

    fn jumps_away() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::BCond {
    fn fall() -> Option<usize> {
        Some(1)
    }

    /// 条件码最低位取反即逻辑非（`al` / `nv` 不取反）
    fn inverted(&self) -> Option<Self> {
        if self.cond.0 >= 14 {
            return None;
        }
        let mut b = self.clone();
        b.cond = aarch64::Cond(self.cond.0 ^ 1);
        core::mem::swap(&mut b.dest, &mut b.fall);
        core::mem::swap(&mut b.dest_args, &mut b.fall_args);
        Some(b)
    }
}

impl<'a> MachineOp<'a> for aarch64::Cbz {
    fn fall() -> Option<usize> {
        Some(1)
    }
}

impl<'a> MachineOp<'a> for aarch64::Cbnz {
    fn fall() -> Option<usize> {
        Some(1)
    }
}

impl<'a> MachineOp<'a> for aarch64::Tbz {
    fn fall() -> Option<usize> {
        Some(1)
    }
}

impl<'a> MachineOp<'a> for aarch64::Tbnz {
    fn fall() -> Option<usize> {
        Some(1)
    }
}

impl<'a> MachineOp<'a> for aarch64::Fallthrough {
    fn fall() -> Option<usize> {
        Some(0)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldr {
    fn plain_operands() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldar {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::LdarB {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::StlrB {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::LdarH {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::StlrH {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::LdarW {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::StlrW {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Stlr {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldrb {
    fn plain_operands() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldrh {
    fn plain_operands() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldrsb {
    fn plain_operands() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldrsh {
    fn plain_operands() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldrsw {
    fn plain_operands() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Str {
    fn plain_operands() -> bool {
        true
    }

    const STORED_VALUE: Option<fn(&Self) -> Option<ValueId>> = Some(|op| Some(op.data));

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Strb {
    fn plain_operands() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Strh {
    fn plain_operands() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl Isa for Aarch64 {
    type IntWidth = Bits<64>;
    /// 浮点 / SIMD 的溢出槽 16 字节（放得下 128 位向量）
    type FloatWidth = Bits<128>;
    /// `aarch64.cfi`：先 `.cfi_def_cfa_offset`，再各寄存器的 `.cfi_offset`（DWARF：x 为 0–30，v / d 为 64–95）
    fn unwind_info(&self) -> bool {
        self.unwind
    }

    fn frame_info(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, cfa: i64, saves: &[(RegClass, u8, i64)]) {
        if !self.unwind {
            return;
        }
        cx.put(c, &aarch64::Cfi { kind: aarch64::Cfi::DEF_CFA_OFFSET, reg: 31, offset: cfa, ..Default::default() });
        for &(class, r, offset) in saves {
            let reg = match class {
                RegClass::Int => u16::from(r),
                _ => 64 + u16::from(r),
            };
            cx.put(c, &aarch64::Cfi { kind: aarch64::Cfi::OFFSET, reg, offset, ..Default::default() });
        }
    }


    /// `ldr` / `str`（含 `ldur` / `stur`）的基址与 `add` / `sub` 立即数的源：新偏移须放得进缩放的 12 位或 9 位有符号偏移
    fn rebase(&self, cx: &mut Cx<'_, '_>, op: OpId, base: ValueId, to: ValueId, delta: i64, apply: bool) -> bool {
        let fits = |off: i64, size: i64| (off >= 0 && off % size == 0 && off / size < 4096) || (-256..=255).contains(&off);
        let ssa = &*cx.ssa;
        if let Some(mut l) = ssa.op(op).get::<aarch64::Ldr>() {
            let Lo12::Imm(off) = l.offset else { return false };
            let size = match l.rt {
                DataReg::Gpr(g) => if g.wide { 8 } else { 4 },
                DataReg::Fpr(f) => match f.size { FpSize::B => 1, FpSize::H => 2, FpSize::S => 4, FpSize::D => 8, FpSize::Q => 16 },
            };
            if l.rn != base || !fits(off + delta, size) {
                return false;
            }
            if apply {
                l.rn = to;
                l.offset = Lo12::Imm(off + delta);
                l.unscaled = false;
                return cx.ssa.op_mut(op).update(&l).is_ok();
            }
            return true;
        }
        if let Some(mut st) = ssa.op(op).get::<aarch64::Str>() {
            let Lo12::Imm(off) = st.offset else { return false };
            let size = match st.kind {
                DataKind::W | DataKind::Fp(FpSize::S) => 4,
                DataKind::Fp(FpSize::B) => 1,
                DataKind::Fp(FpSize::H) => 2,
                DataKind::Fp(FpSize::Q) => 16,
                _ => 8,
            };
            // 基址之外的 operand（存的值）恰是帧指针的不改
            if st.rn != base || st.data == base || !fits(off + delta, size) {
                return false;
            }
            if apply {
                st.rn = to;
                st.offset = Lo12::Imm(off + delta);
                st.unscaled = false;
                return cx.ssa.op_mut(op).update(&st).is_ok();
            }
            return true;
        }
        if let Some(mut a) = ssa.op(op).get::<aarch64::AddImm>() {
            let Lo12::Imm(k) = a.imm else { return false };
            if a.rn != base || a.lsl12 || !(0..4096).contains(&(k + delta)) {
                return false;
            }
            if apply {
                a.rn = to;
                a.imm = Lo12::Imm(k + delta);
                return cx.ssa.op_mut(op).update(&a).is_ok();
            }
            return true;
        }
        if let Some(sb) = ssa.op(op).get::<aarch64::SubImm>() {
            // `base - k` = `to + (delta - k)`
            let v = delta - i64::from(sb.imm12);
            if sb.rn != base || sb.lsl12 || !(-4095..4096).contains(&v) {
                return false;
            }
            if apply {
                if v >= 0 {
                    let a = aarch64::AddImm { rn: to, rd: sb.rd, imm: Lo12::Imm(v), lsl12: false, ..Default::default() };
                    let mut c = Cursor { at: mlircontext::At::Before(op) };
                    let new = cx.val(&mut c, &a);
                    let old = cx.ssa.op(op).results()[0];
                    cx.ssa.value_mut(old).replace_all_uses(new);
                    cx.ssa.op_mut(op).erase();
                } else {
                    let mut sb = sb;
                    sb.rn = to;
                    sb.imm12 = (-v) as u16;
                    return cx.ssa.op_mut(op).update(&sb).is_ok();
                }
            }
            return true;
        }
        false
    }

    /// 跳转表的下标不固定寄存器时（占位就是下标）只能在 x0 ~ x15：x16 / x17 是展开用的
    fn use_limit(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, i: usize) -> Option<usize> {
        let t = ssa.op(op).get::<aarch64::BrTable>()?;
        (i == 0 && t.scratch == t.index).then_some(usize::from(aarch64::BrTable::INDEX))
    }

    /// 跳转表展开改写 x16 / x17（下标不固定寄存器时）
    fn clobbers(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Vec<u8> {
        match ssa.op(op).get::<aarch64::BrTable>() {
            Some(t) if t.scratch == t.index => vec![aarch64::BrTable::INDEX, aarch64::BrTable::SCRATCH],
            _ => Vec::new(),
        }
    }

    /// `sxtw x, w; cmp x, #k` → `cmp w, #k`：符号扩展保持相等、有符号与（k 小于 2^31 时）无符号大小关系；N / V（mi / pl / vs / vc）
    /// 在 32 位溢出时会不同，标志有这类使用者（或 ccmp 一类接着改标志的）就不改
    fn narrow_ext_cmp(&self, cx: &mut Cx<'_, '_>, op: OpId) -> bool {
        let ctx = &cx.ssa.ctx().clone();
        let ssa = &*cx.ssa;
        let Some(mut s) = ssa.op(op).get::<aarch64::SubsImm>() else { return false };
        let [r, flags] = ssa.op(op).results()[..] else { return false };
        if ssa.value(r).has_uses() || s.lsl12 {
            return false;
        }
        let Some(d) = ssa.value(s.rn).defining_op() else { return false };
        let Some(x) = ssa.op(d).get::<aarch64::Sbfm>() else { return false };
        if x.immr != 0 || x.imms != 31 {
            return false;
        }
        let narrow_ok = |c: aarch64::Cond| !(4..=7).contains(&c.0);
        let ok = ssa.value(flags).uses().iter().all(|u| {
            let o = ssa.op(u.op);
            if let Some(b) = o.get::<aarch64::BCond>() {
                narrow_ok(b.cond)
            } else if let Some(c) = o.get::<aarch64::Csel>() {
                narrow_ok(c.cond)
            } else if let Some(c) = o.get::<aarch64::Csinc>() {
                narrow_ok(c.cond)
            } else if let Some(c) = o.get::<aarch64::Csinv>() {
                narrow_ok(c.cond)
            } else if let Some(c) = o.get::<aarch64::Csneg>() {
                narrow_ok(c.cond)
            } else {
                false
            }
        });
        if !ok {
            return false;
        }
        let src = x.rn;
        let wide_src = crate::behaviors::same_kind(ctx, ssa.value(src).ty(), ssa.value(s.rn).ty());
        if wide_src {
            return false;
        }
        s.rn = src;
        s.rd = Gpr::w(31);
        if cx.ssa.op_mut(op).update(&s).is_err() {
            return false;
        }
        let h_ty = Gpr::w(31).ty(ctx);
        cx.ssa.value_mut(r).set_ty(h_ty);
        let ext = cx.ssa.op(d).results()[0];
        if !cx.ssa.value(ext).has_uses() {
            cx.ssa.op_mut(d).erase();
        }
        true
    }

    fn imm_offset(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(ValueId, i64)> {
        if let Some(a) = ssa.op(op).get::<aarch64::AddImm>() {
            let Lo12::Imm(k) = a.imm else { return None };
            return (!a.lsl12).then_some((a.rn, k));
        }
        let sb = ssa.op(op).get::<aarch64::SubImm>()?;
        (!sb.lsl12).then_some((sb.rn, -i64::from(sb.imm12)))
    }

    fn regs(&self, ctx: &Context, with_fp: bool) -> RegFile {
        let mut callee: Vec<u8> = (19..=28).collect();
        if with_fp {
            callee.push(29);
        }
        RegFile {
            classes: vec![
                ClassRegs { class: RegClass::Int, caller: (0..=17).chain(self.x18.then_some(18)).chain([30]).collect(), callee, sink: None, ty: Gpr::x(0).ty(ctx) },
                ClassRegs { class: RegClass::Float, caller: (0..=7).chain(16..=31).collect(), callee: (8..=15).collect(), sink: None, ty: Fpr::new(FpSize::D, 0).ty(ctx) },
            ],
            sp: 31,
            fp: 29,
            lr: Some(30),
        }
    }

    fn roles(&self) -> &Roles {
        &self.roles
    }

    fn branch_scratch(&self) -> &[(RegClass, u8)] {
        &[(RegClass::Int, 16), (RegClass::Int, 17)]
    }

    fn narrow(&self, ctx: &Context, t: Ty) -> Option<(u64, u64)> {
        if let Ok(g) = Gpr::from_type(ctx, t) {
            return (!g.wide).then_some((4, 8));
        }
        match Fpr::from_type(ctx, t).ok()?.size {
            FpSize::B => Some((1, 16)),
            FpSize::H => Some((2, 16)),
            FpSize::S => Some((4, 16)),
            FpSize::D => Some((8, 16)),
            FpSize::Q => None,
        }
    }

    /// 有 128 位值（`q` / 向量）跨调用活着时不用 v8–v15：AAPCS64 只保证它们的低 64 位跨调用保存，被调者也只需存低 64 位，
    /// 当作调用者保存会弄坏调用方的 d8–d15，当作被调者保存又放不住跨调用的向量
    /// x14 是大偏移现算地址的临时寄存器：平时照常分配，栈帧大到偏移放不进缩放的 12 位（4 字节访问 4095 × 4）时不用它重分
    fn addr_scratch(&self) -> Option<(RegClass, u8, i64)> {
        Some((RegClass::Int, ADDR, 4095 * 4))
    }

    fn regs_in(&self, ssa: &StaticSingleAssignment<'_>, region: RegionId, with_fp: bool) -> RegFile {
        let ctx = ssa.ctx();
        let mut regs = self.regs(ctx, with_fp);
        let wide = |t: Ty| Fpr::from_type(ctx, t).is_ok_and(|f| f.size == FpSize::Q) || <aarch64::VRegList as mlirformat::Reg>::from_type(ctx, t).is_ok();
        // v8–v15 被调用方只保存低 64 位：只有调用之后还活着的 128 位值才不能放进它们（同 LLVM 按活跃区间看）。
        // 块级活跃分析（只看 128 位值；块参数在块头定义，跳转实参是终结符的 operand），再逐块从块末往前扫到每个调用。
        // 不返回的调用（`bl` panic 之后 `brk`）之后什么都不活，不算
        let roles = &self.roles;
        let blocks = ssa.region(region).blocks().to_vec();
        let index: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(k, &b)| (b, k)).collect();
        let mut live_in: Vec<BTreeSet<ValueId>> = vec![BTreeSet::new(); blocks.len()];
        // 块 `k` 末尾活着的 128 位值（各后继块头活着的并起来）
        let live_out = |live_in: &[BTreeSet<ValueId>], k: usize| -> BTreeSet<ValueId> {
            let mut out = BTreeSet::new();
            if let Some(t) = ssa.block(blocks[k]).ops().last() {
                for s in ssa.op(t).successors() {
                    out.extend(live_in[index[s]].iter().copied());
                }
            }
            out
        };
        // 从块末往前扫：`at_call` 在每个调用处拿到调用之后活着的值
        let scan = |k: usize, mut live: BTreeSet<ValueId>, at_call: &mut dyn FnMut(&BTreeSet<ValueId>)| -> BTreeSet<ValueId> {
            let ops: Vec<OpId> = ssa.block(blocks[k]).ops().collect();
            for &o in ops.iter().rev() {
                for r in ssa.op(o).results() {
                    live.remove(r);
                }
                if roles.is_call(ssa, o) {
                    at_call(&live);
                }
                for &x in ssa.op(o).operands() {
                    if wide(ssa.value(x).ty()) {
                        live.insert(x);
                    }
                }
            }
            for a in ssa.block(blocks[k]).args() {
                live.remove(a);
            }
            live
        };
        let mut changed = true;
        while changed {
            changed = false;
            for k in (0..blocks.len()).rev() {
                let li = scan(k, live_out(&live_in, k), &mut |_| {});
                if li != live_in[k] {
                    live_in[k] = li;
                    changed = true;
                }
            }
        }
        let mut has_vec = false;
        for k in 0..blocks.len() {
            scan(k, live_out(&live_in, k), &mut |live| has_vec |= !live.is_empty());
        }
        if has_vec {
            for k in &mut regs.classes {
                if k.class == RegClass::Float {
                    k.callee.clear();
                }
            }
        }
        regs
    }

    fn reg_of(&self, ctx: &Context, t: Ty) -> Option<(RegClass, Option<u8>)> {
        reg_of(ctx, t)
    }

    /// `ld2..4` / `st2..4` / `tbl` 多表的连号向量寄存器：Q2 / Q3 / Q4 是第 2 / 3 / 4 类，模 32 绕回、不对齐
    fn tuples(&self) -> Vec<Tuple> {
        (2..=4).map(|n| Tuple { class: RegClass::new(n), base: RegClass::Float, n, modulus: 32 }).collect()
    }

    fn tuple_op(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<TupleOp> {
        if ssa.op(op).is::<aarch64::VTuple>() {
            return Some(TupleOp::Make);
        }
        ssa.op(op).get::<aarch64::VTupleGet>().map(|g| TupleOp::Get(g.index))
    }

    fn tuple_get(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, tuple: ValueId, i: u8) -> ValueId {
        let ctx = &cx.ssa.ctx().clone();
        let l = <aarch64::VRegList as mlirformat::Reg>::from_type(ctx, cx.ssa.value(tuple).ty()).expect("元组类型");
        let rd = aarch64::VReg { q: l.q, size: l.size, num: l.num.map(|n| (n + i) % 32) };
        cx.val(c, &aarch64::VTupleGet { tuple, index: i, rd, ..Default::default() })
    }

    fn tuple_make(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, parts: &[ValueId], ty: Ty) -> ValueId {
        let ctx = &cx.ssa.ctx().clone();
        let rd = <aarch64::VRegList as mlirformat::Reg>::from_type(ctx, ty).expect("元组类型");
        cx.val(c, &aarch64::VTuple { parts: parts.to_vec(), rd, ..Default::default() })
    }

    fn tuple_part_ty(&self, ctx: &Context, t: Ty, n: u8) -> Ty {
        let l = <aarch64::VRegList as mlirformat::Reg>::from_type(ctx, t).expect("元组类型");
        mlirformat::Reg::ty(aarch64::VReg { q: l.q, size: l.size, num: Some(n) }, ctx)
    }

    /// `bl <符号>` → `b <符号>`（`aarch64.tail_b`），`blr <Xn>` → `br x16 / x17`（`aarch64.tail_br`）；隐式读参数寄存器与读回的 x30
    /// `bl`，以及跳转地址在 x0–x17 的 `blr`（尾声不恢复这些寄存器，拆完栈帧地址还在）
    fn can_tail_call(&self, ssa: &StaticSingleAssignment<'_>, call: OpId) -> bool {
        let ctx = ssa.ctx();
        if ssa.op(call).is::<aarch64::Bl>() {
            return true;
        }
        ssa.op(call).get::<aarch64::Blr>().is_some_and(|blr| matches!(reg_of(ctx, ssa.value(blr.rn).ty()), Some((RegClass::Int, Some(n))) if n <= 17))
    }

    fn tail_call(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, call: OpId, ra: Option<ValueId>) -> bool {
        let ctx = &cx.ssa.ctx().clone();
        // 间接调用：`br` 经 x16 / x17 跳（同 LLVM TCRETURNri，兼容 BTI），地址不在这两个里先拷进 x16
        if let Some(blr) = cx.ssa.op(call).get::<aarch64::Blr>() {
            let Some((RegClass::Int, Some(n))) = reg_of(ctx, cx.ssa.value(blr.rn).ty()) else { return false };
            if n > 17 {
                return false;
            }
            let rn = if n >= 16 { blr.rn } else { self.mv(cx, c, blr.rn, 16) };
            let mut implicit_uses = blr.implicit_uses.clone();
            implicit_uses.extend(ra);
            cx.put(c, &aarch64::TailBr { rn, implicit_uses });
            return true;
        }
        let Some(bl) = cx.ssa.op(call).get::<aarch64::Bl>() else { return false };
        let mut implicit_uses = bl.implicit_uses.clone();
        implicit_uses.extend(ra);
        cx.put(c, &aarch64::TailB { callee: bl.callee.clone(), implicit_uses });
        true
    }

    fn assign(&self, ctx: &Context, t: Ty, n: u8) -> Ty {
        if let Ok(l) = <aarch64::VRegList as mlirformat::Reg>::from_type(ctx, t) {
            return mlirformat::Reg::ty(aarch64::VRegList { num: Some(n), ..l }, ctx);
        }
        if let Ok(g) = Gpr::from_type(ctx, t) {
            return Gpr { num: Some(n), ..g }.ty(ctx);
        }
        // 向量 `!aarch64.v<排列>`：保留排列。`VReg` 也收 `d`、`s` 等标量寄存器（当成整个 v 寄存器），写回去不是原类型的不算
        if let Ok(v) = <aarch64::VReg as mlirformat::Reg>::from_type(ctx, t)
            && mlirformat::Reg::ty(v, ctx) == t
        {
            return mlirformat::Reg::ty(aarch64::VReg { num: Some(n), ..v }, ctx);
        }
        match Fpr::from_type(ctx, t) {
            Ok(f) => Fpr { num: Some(n), ..f }.ty(ctx),
            Err(()) => t.clone(),
        }
    }

    fn mv(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, src: ValueId, dst: u8) -> ValueId {
        let ctx = &cx.ssa.ctx().clone();
        let t = cx.ssa.value(src).ty();
        if let Ok(f) = Fpr::from_type(ctx, t) {
            if f.size == FpSize::Q {
                return cx.val(c, &aarch64::OrrV { rn: src, rm: src, rd: aarch64::VBytes { q: true, num: Some(dst) }, ..Default::default() });
            }
            return cx.val(c, &aarch64::Fmov { rn: src, rd: FloatReg { size: f.size, num: Some(dst) }, ..Default::default() });
        }
        let wide = Gpr::from_type(ctx, t).map_or(true, |g| g.wide);
        cx.val(c, &aarch64::AddImm { rn: src, rd: Gpr { wide, num: Some(dst) }, imm: Lo12::Imm(0), lsl12: false, ..Default::default() })
    }

    fn load(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, ty: Ty, base: ValueId, off: i64, rd: u8) -> ValueId {
        let ctx = &cx.ssa.ctx().clone();
        let rd = Some(rd);
        let rt = match (Gpr::from_type(ctx, ty), Fpr::from_type(ctx, ty)) {
            (Ok(g), _) => DataReg::Gpr(Gpr { num: rd, ..g }),
            (_, Ok(f)) => DataReg::Fpr(Fpr { num: rd, ..f }),
            _ => DataReg::Gpr(Gpr { wide: true, num: rd }),
        };
        let size = match rt {
            DataReg::Gpr(g) if !g.wide => 4,
            DataReg::Fpr(f) if f.size == FpSize::S => 4,
            DataReg::Fpr(f) if f.size == FpSize::Q => 16,
            _ => 8,
        };
        let (base, off) = self.addr(cx, c, base, off, size);
        cx.val(c, &aarch64::Ldr { rt, rn: base, offset: Lo12::Imm(off), unscaled: false, ..Default::default() })
    }

    fn store(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, v: ValueId, base: ValueId, off: i64) {
        let ctx = &cx.ssa.ctx().clone();
        let kind = kind_of(ctx, cx.ssa.value(v).ty());
        let size = match kind {
            DataKind::W | DataKind::Fp(FpSize::S) => 4,
            DataKind::Fp(FpSize::Q) => 16,
            _ => 8,
        };
        let (base, off) = self.addr(cx, c, base, off, size);
        cx.put(c, &aarch64::Str { data: v, kind, rn: base, offset: Lo12::Imm(off), unscaled: false, ..Default::default() });
    }

    /// 溢出一律写满槽：浮点 / SIMD 按 128 位写 16 字节，通用寄存器按 64 位写 8 字节。写 `w` / `b` / `h` / `s` / `d` 的
    /// 指令都把寄存器其余位清零，写满不改值；共用这个槽的值可能更宽，按宽的读回（op_add64 的向量累加器：初值 `d`、块参数 `q`；
    /// BTreeMap::insert 的搜索下标：块参数 64 位，"没找到"那条边传的是 `ldrh` 出来的 32 位节点长度，只写 4 字节时
    /// `ldr x` 读回的高半截是栈上的旧值，当下标写到野地址）
    fn spill(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, v: ValueId, base: ValueId, off: i64) {
        let ctx = &cx.ssa.ctx().clone();
        let (kind, size) = if Fpr::from_type(ctx, cx.ssa.value(v).ty()).is_ok() { (DataKind::Fp(FpSize::Q), 16) } else { (DataKind::X, 8) };
        let (base, off) = self.addr(cx, c, base, off, size);
        cx.put(c, &aarch64::Str { data: v, kind, rn: base, offset: Lo12::Imm(off), unscaled: false, ..Default::default() });
    }

    /// 浮点 / SIMD 按位宽（[`Isa::spill`] 写满 128 位，按最宽的读回安全）；通用寄存器都当 8
    fn reg_bytes(&self, ctx: &Context, t: Ty) -> u32 {
        // 通用寄存器一律当 8（溢出写满 8 字节，读 `w` / `x` 都对；读回取头一个）
        match (Gpr::from_type(ctx, t), Fpr::from_type(ctx, t)) {
            (Ok(_), _) => 8,
            (_, Ok(f)) => match f.size {
                FpSize::B => 1,
                FpSize::H => 2,
                FpSize::S => 4,
                FpSize::D => 8,
                FpSize::Q => 16,
            },
            _ => 8,
        }
    }

    fn store_pair(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, a: ValueId, b: ValueId, base: ValueId, off: i64) {
        let ctx = &cx.ssa.ctx().clone();
        let x = |v: ValueId| Gpr::from_type(ctx, cx.ssa.value(v).ty()).is_ok_and(|g| g.wide);
        // `stp` 的偏移：imm7 × 8，即 [-512, 504] 里 8 的倍数
        // d 寄存器（被调用者保存的 v8–v15 只保存低 64 位）：SIMD 与浮点的 `stp d`（同 LLVM 序言 `stp d8, d9`）
        let d = |v: ValueId| Fpr::from_type(ctx, cx.ssa.value(v).ty()).is_ok_and(|f| f.size == FpSize::D);
        if x(a) && x(b) && off % 8 == 0 && (-512..=504).contains(&off) {
            cx.put(c, &aarch64::StpX { rt: a, rt2: b, rn: base, offset: mlirformat::PairOff(off), ..Default::default() });
        } else if d(a) && d(b) && off % 8 == 0 && (-512..=504).contains(&off) {
            cx.put(c, &aarch64::StpD { rt: a, rt2: b, rn: base, offset: mlirformat::PairOff::<8>(off), ..Default::default() });
        } else {
            self.store(cx, c, a, base, off);
            self.store(cx, c, b, base, off + 8);
        }
    }

    fn load_pair(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, ty: Ty, base: ValueId, off: i64, ra: u8, rb: u8) {
        let ctx = &cx.ssa.ctx().clone();
        if Gpr::from_type(ctx, ty).is_ok_and(|g| g.wide) && off % 8 == 0 && (-512..=504).contains(&off) {
            cx.put(c, &aarch64::LdpX { rn: base, rt: Gpr::x(ra).into(), rt2: Gpr::x(rb).into(), offset: mlirformat::PairOff(off), ..Default::default() });
        } else if Fpr::from_type(ctx, ty).is_ok_and(|f| f.size == FpSize::D) && off % 8 == 0 && (-512..=504).contains(&off) {
            let r = |n: u8| aarch64::FprD { num: Some(n), ..Default::default() };
            cx.put(c, &aarch64::LdpD { rn: base, rt: r(ra), rt2: r(rb), offset: mlirformat::PairOff::<8>(off), ..Default::default() });
        } else {
            self.load(cx, c, ty, base, off, ra);
            self.load(cx, c, ty, base, off + 8, rb);
        }
    }

    fn post_inc(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<i64> {
        let o = ssa.op(op);
        if let Some(s) = o.get::<aarch64::StrPost>() {
            return Some(s.offset);
        }
        o.get::<aarch64::LdrPost>().map(|l| l.offset)
    }

    fn readd(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, op: OpId, to: ValueId, delta: i64) -> Option<ValueId> {
        let o = cx.ssa.op(op);
        let (k, rd) = if let Some(a) = o.get::<aarch64::AddImm>().filter(|a| !a.lsl12) {
            let Lo12::Imm(k) = a.imm else { return None };
            (k, a.rd)
        } else if let Some(s) = o.get::<aarch64::SubImm>().filter(|s| !s.lsl12) {
            (-i64::from(s.imm12), s.rd)
        } else {
            return None;
        };
        let n = k + delta;
        if n.unsigned_abs() >= 4096 {
            return None;
        }
        Some(if n >= 0 {
            cx.val(c, &aarch64::AddImm { rn: to, rd, imm: Lo12::Imm(n), lsl12: false, ..Default::default() })
        } else {
            cx.val(c, &aarch64::SubImm { rn: to, rd, imm12: n.unsigned_abs() as u16, lsl12: false, ..Default::default() })
        })
    }

    /// `adrp`、`add :lo12:sym`（读 `adrp`，表地址）、`orr` 立即数读零寄存器（装常量）：不读会变的寄存器
    fn remat_op(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        let ctx = ssa.ctx();
        if ssa.op(op).is::<aarch64::Adrp>() {
            return true;
        }
        if let Some(a) = ssa.op(op).get::<aarch64::AddImm>() {
            return matches!(a.imm, Lo12::Symbol(_)) && !a.lsl12 && ssa.value(a.rn).defining::<aarch64::Adrp>().is_some();
        }
        if let Some(o) = ssa.op(op).get::<aarch64::OrrImm>() {
            return Gpr::from_type(ctx, ssa.value(o.rn).ty()).is_ok_and(|g| g.num == Some(31));
        }
        // 浮点零 `fmov s / d, wzr / xzr`、浮点立即数 `fmov s / d, #imm`：一条装出、不读会变的寄存器（同 LLVM 把 FMOV 立即数 /
        // 零当 isAsCheapAsAMove 的重算；寄存器分配前边上重装共用常量的初值，见 regalloc.rs remat_edge_consts）
        if let Some(f) = ssa.op(op).get::<aarch64::FmovToFp>() {
            return Gpr::from_type(ctx, ssa.value(f.rn).ty()).is_ok_and(|g| g.num == Some(31));
        }
        // 读浮点常量池（`adrp` + `add :lo12:__fp_pool.*` 之后 `ldr`，或 `ldr :lo12:` 直接接在 `adrp` 上）：池只读，读可以随处
        // 重做（同 LLVM 常量池读是 invariant load、可重算）；否则常量跨调用占被调用者保存的 d8，序言 / 尾声每次存取
        // （json Value::deserialize 一个浮点常量，每次调用 `str d8` / `ldr d8`，cg-r23 各 0.7M）
        if let Some(l) = ssa.op(op).get::<aarch64::Ldr>() {
            let pool = |s: &aarch64::Symbol| s.name.starts_with("__fp_pool.");
            return match &l.offset {
                Lo12::Symbol(s) => pool(s) && ssa.value(l.rn).defining::<aarch64::Adrp>().is_some(),
                Lo12::Imm(_) => ssa.value(l.rn).defining::<aarch64::AddImm>().is_some_and(|a| {
                    matches!(&a.imm, Lo12::Symbol(s) if pool(s)) && !a.lsl12 && ssa.value(a.rn).defining::<aarch64::Adrp>().is_some()
                }),
            };
        }
        ssa.op(op).is::<aarch64::FmovImm>() || ssa.op(op).is::<aarch64::MoviB>() || ssa.op(op).is::<aarch64::MoviS>()
    }

    fn add_const(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, base: ValueId, v: i64, rd: u8) -> ValueId {
        let rd_g = Gpr::x(rd);
        let m = v.unsigned_abs();
        if m < 4096 {
            return if v >= 0 {
                cx.val(c, &aarch64::AddImm { rn: base, rd: rd_g, imm: Lo12::Imm(v), lsl12: false, ..Default::default() })
            } else {
                cx.val(c, &aarch64::SubImm { rn: base, rd: rd_g, imm12: m as u16, lsl12: false, ..Default::default() })
            };
        }
        if m < 1 << 24 {
            let (hi, lo) = ((m >> 12) as u16, (m & 0xFFF) as u16);
            let mut r = base;
            if v >= 0 {
                r = cx.val(c, &aarch64::AddImm { rn: r, rd: rd_g, imm: Lo12::Imm(i64::from(hi)), lsl12: true, ..Default::default() });
                if lo != 0 {
                    r = cx.val(c, &aarch64::AddImm { rn: r, rd: rd_g, imm: Lo12::Imm(i64::from(lo)), lsl12: false, ..Default::default() });
                }
            } else {
                r = cx.val(c, &aarch64::SubImm { rn: r, rd: rd_g, imm12: hi, lsl12: true, ..Default::default() });
                if lo != 0 {
                    r = cx.val(c, &aarch64::SubImm { rn: r, rd: rd_g, imm12: lo, lsl12: false, ..Default::default() });
                }
            }
            return r;
        }
        let k = li(cx, c, v, ADDR);
        cx.val(c, &aarch64::AddExt { rn: base, rm: k, rd: rd_g, option: 3, amount: 0, ..Default::default() })
    }

    fn jump(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, dest: BlockId, fall: bool) {
        if fall {
            cx.put(c, &aarch64::Fallthrough { dest, dest_args: Vec::new() });
        } else {
            cx.put(c, &aarch64::B { dest, dest_args: Vec::new(), ..Default::default() });
        }
    }
}
