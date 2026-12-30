//! `X86RegAlloc`：x86 方言（x86-64，SysV）的寄存器分配与栈帧，跑在 [`LlvmToX86`](crate::LlvmToX86) 之后。
//! 步骤见 `regalloc.rs`（分配交给 unoalloc）；这里是 x86 的寄存器表、op 角色与发射：
//!
//! - 通用寄存器（编号 rax 0、rcx 1、rdx 2、rbx 3、rsp 4、rbp 5、rsi 6、rdi 7、r8–r15）：调用者保存的 rax rcx rdx rsi rdi r8–r11 先用，
//!   被调用者保存的 rbx r12–r15（不作帧指针时还有 rbp）；rsp 不参与分配。
//! - 向量寄存器：xmm0–xmm15 都是调用者保存的（SysV）。
//! - 返回地址在栈上（没有返回地址寄存器）：进入时 `rsp ≡ 8 (mod 16)`，帧大小按此对齐（[`Isa::entry_pushed`]）。
//! - 拷贝是 `mov r64, r64` 与 `movaps`；两地址指令（`add`、`imul`、`shl`、`setcc`、`cmovcc`、`addsd` …）的结果复用第 0 个 operand；
//!   调用是 `call` / `call r64`，返回是 `ret`；跳转经 `jmp` / 落空 / `jcc`（落空是第 1 个后继）。
//! - 栈槽 8 字节，访存的位移是 32 位，不用现算地址；常量 / 地址经 `lea`。条件标志是值，不参与分配：
//!   分配插入的 `mov` / `lea` 都不改标志。

use alloc::vec;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;

use functable::Executor;
use mlircontext::{BlockId, IdMap, OpId, RegionId, Ty, ValueId, Context};
use mlirformat::dialects::x86::{self, Addr, Disp, Gpr, Size, VecWidth, Vreg};
use mlircontext::StaticSingleAssignment;
use mlirformat::Reg;
use unoalloc::{Bits, RegClass};

use crate::behaviors::{MachineOp, Roles};
use super::pre_regalloc::PreRegAllocStep;
use super::regalloc::{self, ClassRegs, Config, Cursor, Cx, Isa, RegFile, bodies, ops};
use super::target_pass::{DeadSlotElimStep, PostRaForwardStep, Step, finish};
use crate::{Pass, PassCx, PassError};

/// x86-64 的寄存器分配与栈帧，连同分配前后的优化；拆开的见 [`RegAllocOnly`](crate::RegAllocOnly)
pub struct X86RegAlloc {
    fast: bool,
    unwind: bool,
}

impl Default for X86RegAlloc {
    fn default() -> Self {
        Self::new()
    }
}

impl X86RegAlloc {
    pub fn new() -> Self {
        Self { fast: false, unwind: false }
    }

    /// 用 unoalloc 的 Fastalloc（O0：编译快、产物差些）；缺省用 Ion（O1 及以上）
    pub fn fast(mut self, on: bool) -> Self {
        self.fast = on;
        self
    }

    /// 出展开信息：序言之后放上调用帧信息（`x86.cfi`，目标文件写进 `.eh_frame`）；缺省不出
    pub fn unwind_tables(mut self, on: bool) -> Self {
        self.unwind = on;
        self
    }
}

impl Config for X86RegAlloc {
    type Isa = X86;

    fn isa(&self) -> X86 {
        X86 { unwind: self.unwind, ..X86::new() }
    }

    fn is_fast(&self) -> bool {
        self.fast
    }

    fn allocate(&self, (exec, cx): (&(impl Executor + Sync), PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), String> {
        regalloc::run(exec, ssa, cx.dialects(), op, &self.isa(), self.fast)?;
        short_consts(ssa, op);
        Ok(())
    }
}

impl<E: Executor + Sync> Pass<E> for X86RegAlloc {
    fn name(&self) -> &str {
        "x86-regalloc"
    }

    /// 逐函数分配，函数间互不依赖：按函数并行
    fn per_function(&self) -> bool {
        true
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        PreRegAllocStep::run((exec, cx), ssa, op, self)
            .and_then(|()| self.allocate((exec, cx), ssa, op))
            .and_then(|()| PostRaForwardStep::run((exec, cx), ssa, op, self))
            .and_then(|()| DeadSlotElimStep::run((exec, cx), ssa, op, self))
            .map_err(|e| PassError::new(Pass::<E>::name(self), e))?;
        finish(ssa, op);
        Ok(())
    }
}

/// 分配之后：装进 64 位寄存器的非负、放得进 31 位的常数改用 32 位形式 `mov r32, imm32`（5 字节，写 32 位清高 32 位；同 LLVM
/// 的 MOV32ri），不用 7 字节的 `mov r64, imm32`（REX.W C7 /0）。只改结果的位宽，编号不变；读它的 op 按各自的宽度读。
/// 放在分配之后：分配前改成 `r32` 的话与 64 位的拷贝不同宽，拷贝提示不认，实参寄存器前会多出拷贝
fn short_consts(ssa: &mut StaticSingleAssignment<'_>, op: OpId) {
    let ctx = &ssa.ctx().clone();
    for region in bodies(ssa, op) {
        for o in ops(ssa, region) {
            let Some(m) = ssa.op(o).get::<x86::MovRi>() else { continue };
            if m.old.is_some() || m.rd.size != Size::Q || m.rd.num.is_none() || !(0..=i64::from(i32::MAX)).contains(&m.imm) {
                continue;
            }
            let r = ssa.op(o).results()[0];
            let ty = Gpr { size: Size::D, ..m.rd }.ty(ctx);
            ssa.value_mut(r).set_ty(ty);
        }
    }
}

/// `cmovCC dst(=src1), src2` 换成 `cmov!CC dst(=src2), src1`（条件取反、两个源对调，结果相同），新 op 放在原处之前，返回新结果
fn invert_cmov(cx: &mut Cx<'_, '_>, o: OpId) -> Option<ValueId> {
    let mut c = Cursor { at: mlircontext::At::Before(o) };
    if let Some(m) = cx.ssa.op(o).get::<x86::CmovoRr>() {
        return Some(cx.val(&mut c, &x86::CmovnoRr { src1: m.src2, src2: m.src1, flags: m.flags, enc: m.enc, dst: m.dst, ..Default::default() }));
    }
    if let Some(m) = cx.ssa.op(o).get::<x86::CmovnoRr>() {
        return Some(cx.val(&mut c, &x86::CmovoRr { src1: m.src2, src2: m.src1, flags: m.flags, enc: m.enc, dst: m.dst, ..Default::default() }));
    }
    if let Some(m) = cx.ssa.op(o).get::<x86::CmovbRr>() {
        return Some(cx.val(&mut c, &x86::CmovaeRr { src1: m.src2, src2: m.src1, flags: m.flags, enc: m.enc, dst: m.dst, ..Default::default() }));
    }
    if let Some(m) = cx.ssa.op(o).get::<x86::CmovaeRr>() {
        return Some(cx.val(&mut c, &x86::CmovbRr { src1: m.src2, src2: m.src1, flags: m.flags, enc: m.enc, dst: m.dst, ..Default::default() }));
    }
    if let Some(m) = cx.ssa.op(o).get::<x86::CmoveRr>() {
        return Some(cx.val(&mut c, &x86::CmovneRr { src1: m.src2, src2: m.src1, flags: m.flags, enc: m.enc, dst: m.dst, ..Default::default() }));
    }
    if let Some(m) = cx.ssa.op(o).get::<x86::CmovneRr>() {
        return Some(cx.val(&mut c, &x86::CmoveRr { src1: m.src2, src2: m.src1, flags: m.flags, enc: m.enc, dst: m.dst, ..Default::default() }));
    }
    if let Some(m) = cx.ssa.op(o).get::<x86::CmovbeRr>() {
        return Some(cx.val(&mut c, &x86::CmovaRr { src1: m.src2, src2: m.src1, flags: m.flags, enc: m.enc, dst: m.dst, ..Default::default() }));
    }
    if let Some(m) = cx.ssa.op(o).get::<x86::CmovaRr>() {
        return Some(cx.val(&mut c, &x86::CmovbeRr { src1: m.src2, src2: m.src1, flags: m.flags, enc: m.enc, dst: m.dst, ..Default::default() }));
    }
    if let Some(m) = cx.ssa.op(o).get::<x86::CmovsRr>() {
        return Some(cx.val(&mut c, &x86::CmovnsRr { src1: m.src2, src2: m.src1, flags: m.flags, enc: m.enc, dst: m.dst, ..Default::default() }));
    }
    if let Some(m) = cx.ssa.op(o).get::<x86::CmovnsRr>() {
        return Some(cx.val(&mut c, &x86::CmovsRr { src1: m.src2, src2: m.src1, flags: m.flags, enc: m.enc, dst: m.dst, ..Default::default() }));
    }
    if let Some(m) = cx.ssa.op(o).get::<x86::CmovpRr>() {
        return Some(cx.val(&mut c, &x86::CmovnpRr { src1: m.src2, src2: m.src1, flags: m.flags, enc: m.enc, dst: m.dst, ..Default::default() }));
    }
    if let Some(m) = cx.ssa.op(o).get::<x86::CmovnpRr>() {
        return Some(cx.val(&mut c, &x86::CmovpRr { src1: m.src2, src2: m.src1, flags: m.flags, enc: m.enc, dst: m.dst, ..Default::default() }));
    }
    if let Some(m) = cx.ssa.op(o).get::<x86::CmovlRr>() {
        return Some(cx.val(&mut c, &x86::CmovgeRr { src1: m.src2, src2: m.src1, flags: m.flags, enc: m.enc, dst: m.dst, ..Default::default() }));
    }
    if let Some(m) = cx.ssa.op(o).get::<x86::CmovgeRr>() {
        return Some(cx.val(&mut c, &x86::CmovlRr { src1: m.src2, src2: m.src1, flags: m.flags, enc: m.enc, dst: m.dst, ..Default::default() }));
    }
    if let Some(m) = cx.ssa.op(o).get::<x86::CmovleRr>() {
        return Some(cx.val(&mut c, &x86::CmovgRr { src1: m.src2, src2: m.src1, flags: m.flags, enc: m.enc, dst: m.dst, ..Default::default() }));
    }
    if let Some(m) = cx.ssa.op(o).get::<x86::CmovgRr>() {
        return Some(cx.val(&mut c, &x86::CmovleRr { src1: m.src2, src2: m.src1, flags: m.flags, enc: m.enc, dst: m.dst, ..Default::default() }));
    }
    None
}

/// 栈指针、帧指针的编号
const RSP: u8 = 4;
const RBP: u8 = 5;

/// 值的寄存器：类与物理编号（`None` 为虚拟）
pub(super) fn reg_of(ctx: &Context, t: Ty) -> Option<(RegClass, Option<u8>)> {
    if let Ok(g) = Gpr::from_type(ctx, t) {
        return Some((RegClass::Int, g.num));
    }
    Vreg::from_type(ctx, t).ok().map(|v| (RegClass::Float, v.num))
}

/// `[base + off]`
fn disp(off: i64) -> Addr {
    Addr { disp: Disp::Imm(off), ..Addr::default() }
}

/// 内存操作数是 `[sp + 常量]`（没有变址）时的常量
fn sp_disp(base: Option<ValueId>, index: Option<ValueId>, addr: &Addr, sp: ValueId) -> Option<i64> {
    match (&addr.disp, base, index) {
        (Disp::Imm(d), Some(b), None) if b == sp && !addr.rip => Some(*d),
        _ => None,
    }
}

/// x86 的发射与 op 角色表
pub(super) struct X86 {
    roles: Roles,
    /// 出调用帧信息（[`X86RegAlloc::unwind_tables`]）
    unwind: bool,
}

/// x86 机器 op 的事实表（分配前调度认拷贝用）
pub(super) fn roles() -> Roles {
    X86::new().roles
}

impl X86 {
    fn new() -> Self {
        let mut roles = Roles::default();
        roles.add::<x86::MovRr>().add::<x86::MovapsRr>().add::<x86::LeaRm>().add::<x86::MovRi>();
        roles.add::<x86::Call>().add::<x86::CallR64>().add::<x86::Ret>().add::<x86::JccRel32>().add::<x86::Fallthrough>().add::<x86::Invoke>();
        roles.add::<x86::MovRm>().add::<x86::MovMr>().add::<x86::MovMi>().add::<x86::MovsdRm>().add::<x86::MovsdMr>().add::<x86::MovssRm>().add::<x86::MovssMr>();
        roles.add::<x86::MovupsRm>().add::<x86::MovupsMr>().add::<x86::MovdquRm>().add::<x86::MovdquMr>();
        roles.add::<x86::MovsxRm>().add::<x86::MovsxdRm>().add::<x86::MovzxRm>();
        add_two_address(&mut roles);
        Self { roles, unwind: false }
    }
}

/// `mov r64, r64` 是拷贝（8 / 16 位的合并旧值，不算）
impl<'a> MachineOp<'a> for x86::MovRr {
    const COPY_SRC: Option<fn(&Self) -> Option<ValueId>> = Some(|op| (op.old.is_none() && op.rd.size == Size::Q).then_some(op.src));
}

/// `movaps` 是拷贝
/// 装立即数（`mov r, imm` / `movabs`）：可在用处重做（同 aarch64 的 movz / movn）。写 8 / 16 位、要并入旧值的不算。
/// 原来 x86 没有可重做的常量：bitcount 里 `mov rsi, 0` 溢出到栈再逐个读出，movabs 掩码跨调用占被调用者保存寄存器
impl<'a> MachineOp<'a> for x86::MovRi {
    const REMAT: Option<fn(&Self) -> bool> = Some(|op| op.old.is_none());
}

impl<'a> MachineOp<'a> for x86::MovapsRr {
    const COPY_SRC: Option<fn(&Self) -> Option<ValueId>> = Some(|op| Some(op.src1));
}

/// `lea rd, [sp + k]`
impl<'a> MachineOp<'a> for x86::LeaRm {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

/// 调用并终结本块：正常返回落空到第 0 个后继
impl<'a> MachineOp<'a> for x86::Invoke {
    fn is_call() -> bool {
        true
    }

    fn fall() -> Option<usize> {
        Some(0)
    }

    /// 间接调用的 `rsp` 操作数同 `call_r64`：压返回地址的隐式读，不占出参区
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        (self.rsp == Some(sp)).then_some(-8)
    }
}

impl<'a> MachineOp<'a> for x86::Call {
    fn is_call() -> bool {
        true
    }
}

/// 间接调用：`rsp` 操作数是"压返回地址"的隐式读，不占出参区（偏移 -8：出参区大小按 `偏移 + 8` 算）
impl<'a> MachineOp<'a> for x86::CallR64 {
    fn is_call() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        (self.rsp == sp).then_some(-8)
    }
}

impl<'a> MachineOp<'a> for x86::Ret {
    fn is_ret() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for x86::JccRel32 {
    fn fall() -> Option<usize> {
        Some(1)
    }

    /// 条件码最低位取反即逻辑非
    fn inverted(&self) -> Option<Self> {
        let mut j = self.clone();
        j.cond ^= 1;
        core::mem::swap(&mut j.dest, &mut j.fall);
        core::mem::swap(&mut j.dest_args, &mut j.fall_args);
        Some(j)
    }
}

impl<'a> MachineOp<'a> for x86::Fallthrough {
    fn fall() -> Option<usize> {
        Some(0)
    }
}

impl<'a> MachineOp<'a> for x86::MovRm {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovMr {
    const STORED_VALUE: Option<fn(&Self) -> Option<ValueId>> = Some(|op| Some(op.src));

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovMi {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovsdRm {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovsdMr {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovssRm {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovssMr {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovupsRm {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovupsMr {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovdquRm {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovdquMr {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovsxRm {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovsxdRm {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovzxRm {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

/// 两地址指令：结果与第 0 个 operand 同一个寄存器。同时生成 `add_two_address` 把它们登记进 [`Roles`]（清单只写一处）
macro_rules! two_address {
    ($($t:ident),* $(,)?) => {
        $(
            impl<'a> MachineOp<'a> for x86::$t {
                fn tied() -> Option<usize> {
                    Some(0)
                }
            }
        )*

        fn add_two_address(roles: &mut Roles) {
            $(roles.add::<x86::$t>();)*
        }
    };
}

two_address!(
    AddRr, AddRi, SubRr, SubRi, AndRr, AndRi, OrRr, OrRi,
    XorRr, XorRi, AdcRr, SbbRr, ImulRr, NegR, NotR, ShlRi,
    ShrRi, SarRi, ShlRf, ShrRf, SarRf, SetoR, SetnoR, SetbR,
    SetaeR, SeteR, SetneR, SetbeR, SetaR, SetsR, SetnsR, SetpR,
    SetnpR, SetlR, SetgeR, SetleR, SetgR, CmovoRr, CmovnoRr, CmovbRr,
    CmovaeRr, CmoveRr, CmovneRr, CmovbeRr, CmovaRr, CmovsRr, CmovnsRr, CmovpRr,
    CmovnpRr, CmovlRr, CmovgeRr, CmovleRr, CmovgRr, AddsdRr, SubsdRr, MulsdRr,
    DivsdRr, AddssRr, SubssRr, MulssRr, DivssRr, XorpsRr, AndpsRr, AndnpsRr,
    OrpsRr, AndpdRr, MaxsdRr, MinsdRr, MaxssRr, MinssRr, Cvtsi2sdRr, Cvtsi2ssRr,
    Cvtss2sdRr, Cvtsd2ssRr, SqrtsdRr, SqrtssRr, BsrRr, BsfRr, BswapR, XaddMr,
    XchgMr, RolRi, RorRi, RolRf, RorRf,
    // 128 位向量（`llvm_to_x86/vec.rs`）
    PaddbRr, PaddwRr, PadddRr, PaddqRr, PsubbRr, PsubwRr, PsubdRr, PsubqRr,
    PandRr, PandnRr, PorRr, PxorRr, PmullwRr, PmuludqRr, PunpckldqRr, PunpcklqdqRr,
    PunpcklbwRr, PsllwRi, PslldRi, PsllqRi, PsrlwRi, PsrldRi, PsrlqRi, PsrawRi,
    PsradRi, PcmpeqbRr, PcmpeqwRr, PcmpeqdRr, PcmpgtbRr, PcmpgtwRr, PcmpgtdRr, CmppsRri,
    CmppdRri, AddpsRr, AddpdRr, SubpsRr, SubpdRr, MulpsRr, MulpdRr, DivpsRr,
    DivpdRr, PinsrwRgi,
    // 目标特性内建（`llvm_to_x86/intr.rs` 的 X86Intrinsic）
    PshufbRr, PmulhuwRr, PmaddubswRr, PclmulqdqRri, Sha256msg1Rr, Sha256msg2Rr, Sha256rnds2Rrf,
    // 短向量 shufflevector / 截断（c9209f653）
    PunpcklwdRr, PackssdwRr, PacksswbRr, PackuswbRr,
    // insertelement 64 位道的第 0 道（078349320）
    MovsdRr,
);

/// 通用寄存器的编码号 → DWARF 寄存器号（SysV x86-64：rax 0、rdx 1、rcx 2、rbx 3、rsi 4、rdi 5、rbp 6、rsp 7、r8–r15 同号）
const DWARF_GPR: [u16; 16] = [0, 2, 1, 3, 7, 6, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15];

impl Isa for X86 {
    /// 可交换的两地址指令（add / and / or / xor / imul 的寄存器形式）：绑定结果的 src1 之后还要用、src2 在本块定义且在这里用完时，
    /// 交换两者（同 LLVM TwoAddressInstruction 的 isProfitableToCommute），绑定的是死在这里的那个，分配器不必先拷一份
    fn commute(&self, cx: &mut Cx<'_, '_>, region: RegionId) {
        let ctx = &cx.ssa.ctx().clone();
        for b in cx.ssa.region(region).blocks().to_vec() {
            let ops: Vec<OpId> = cx.ssa.block(b).ops().collect();
            // 各 op 在块里的次序。中途新建的 op 不在里面：它们都建在正处理的那条之前，不算"之后"
            let order: IdMap<OpId, usize> = ops.iter().enumerate().map(|(k, &o)| (o, k)).collect();
            // 各值在本块里最后一次使用、别的块里有没有用处，问到时求一次：下面的改写只在同一条里对调操作数、把用处换给建在
            // 原处的新 op，不改变"之后还用不用"（上万处使用的值，每条都从头找是平方级的）
            let last: RefCell<IdMap<ValueId, (Option<usize>, bool)>> = RefCell::default();
            let last_use = |ssa: &StaticSingleAssignment<'_>, v: ValueId| {
                *last.borrow_mut().entry(v).or_insert_with(|| {
                    let uses = ssa.value(v).uses();
                    (uses.iter().filter_map(|u| order.get(&u.op).copied()).max(), uses.iter().any(|u| ssa.op(u.op).parent_block() != Some(b)))
                })
            };
            for (at, &o) in ops.iter().enumerate() {
                let later_here = |ssa: &StaticSingleAssignment<'_>, v: ValueId| last_use(ssa, v).0.is_some_and(|k| k > at);
                let later = |ssa: &StaticSingleAssignment<'_>, v: ValueId| last_use(ssa, v).1 || later_here(ssa, v);
                // `and r, imm` 的结果没人用、只用它的标志（选指令把 `and` 后的 `cmp 0` 省掉、直接读 `and` 的标志）：换成 `test r, imm`
                // ——and 两地址会破坏 r，r 之后还要用就得先拷（kern::ops::minmax 奇偶测试 `mov x3, x11; and x3, 1; cmovne`）；
                // 标志一样（ZF / SF / PF 按结果，CF = OF = 0）
                if let Some(a) = cx.ssa.op(o).get::<x86::AndRi>()
                    && let [r, f] = cx.ssa.op(o).results()[..]
                    && !cx.ssa.value(r).has_uses()
                {
                    let width = Gpr::from_type(ctx, cx.ssa.value(r).ty()).ok().map(|g| match g.size {
                        Size::B => x86::OpWidth::W8,
                        Size::W => x86::OpWidth::W16,
                        Size::D => x86::OpWidth::W32,
                        Size::Q => x86::OpWidth::W64,
                    });
                    let mut c = Cursor { at: mlircontext::At::Before(o) };
                    let t = cx.val(&mut c, &x86::TestRi { src1: a.src1, imm: a.imm, width, ..Default::default() });
                    cx.ssa.value_mut(f).replace_all_uses(t);
                    cx.ssa.op_mut(o).erase();
                    continue;
                }
                // cmov：绑定结果的 src1（条件不成立时的值）之后还要用、src2 在这里用完时，条件取反、两源对调（同 LLVM
                // TwoAddressInstruction 对 CMOV 的交换）：kern::ops::minmax 原来 `mov rsi, rbp; cmovb rsi, rbx`，读入值 rbp 之后还要用，
                // LLVM `cmovae rdx, r10` 直接绑定环里的累加器
                if let [s1, s2, _] = cx.ssa.op(o).operands()[..]
                    && s1 != s2
                    && cx.ssa.op(o).name().starts_with("x86.cmov")
                {
                    let local = cx.ssa.value(s2).block() == Some(b);
                    if later(cx.ssa, s1) && local && !later(cx.ssa, s2) && let Some(n) = invert_cmov(cx, o) {
                        let old = cx.ssa.op(o).results()[0];
                        cx.ssa.value_mut(old).replace_all_uses(n);
                        cx.ssa.op_mut(o).erase();
                    }
                    continue;
                }
                let r = cx.ssa.op(o);
                // 可交换的两地址运算（标量，与 128 位向量的：`movaps xmm3, xmm0; pcmpeqb xmm3, xmm2` 在 xmm2 用完时换成
                // `pcmpeqb xmm2, xmm0`，memchr count_raw find_sse2）
                let commutes = r.is::<x86::AddRr>()
                    || r.is::<x86::AndRr>()
                    || r.is::<x86::OrRr>()
                    || r.is::<x86::XorRr>()
                    || r.is::<x86::ImulRr>()
                    || r.is::<x86::PaddbRr>()
                    || r.is::<x86::PaddwRr>()
                    || r.is::<x86::PadddRr>()
                    || r.is::<x86::PaddqRr>()
                    || r.is::<x86::PandRr>()
                    || r.is::<x86::PorRr>()
                    || r.is::<x86::PxorRr>()
                    || r.is::<x86::PmullwRr>()
                    || r.is::<x86::PmuludqRr>()
                    || r.is::<x86::PcmpeqbRr>()
                    || r.is::<x86::PcmpeqwRr>()
                    || r.is::<x86::PcmpeqdRr>()
                    || r.is::<x86::AddpsRr>()
                    || r.is::<x86::AddpdRr>()
                    || r.is::<x86::MulpsRr>()
                    || r.is::<x86::MulpdRr>();
                let [s1, s2] = r.operands()[..] else { continue };
                if !commutes || s1 == s2 {
                    continue;
                }
                // 在这里用完：本块里先定义（或就是本块的块参数，如环里的累加器）、之后没人用
                let local = cx.ssa.value(s2).block() == Some(b);
                // 两边都在这里用完时，让本块的块参数（环里的累加器）当被绑定的源，结果和它同一个寄存器回环头（同 LLVM
                // TwoAddressInstruction::isProfitableToCommute 偏向与结果去处同寄存器的源）：kern::ops::add64 尾环原来
                // `add r10, rax; mov rax, r10`
                // 累加器是环头的块参数、add 常在环体块里：本块以无条件跳转把结果传回 s2 所在块、恰在 s2 的位置（回边重新定义 s2，
                // s2 在本块末已死，即便环出口还用它），且 s2 在本块后面不再用
                let res = cx.ssa.op(o).results()[0];
                let back = cx.ssa.block(b).last_op().and_then(|t| {
                    let t = cx.ssa.op(t);
                    t.get::<x86::JmpRel32>().map(|j| (j.dest, j.dest_args)).or_else(|| t.get::<x86::Fallthrough>().map(|j| (j.dest, j.dest_args)))
                });
                let carried = back.is_some_and(|(d, args)| args.iter().position(|&a| a == res).is_some_and(|k| cx.ssa.block(d).args().get(k) == Some(&s2)));
                let acc = !later(cx.ssa, s1) && !later_here(cx.ssa, s2) && carried;
                if (later(cx.ssa, s1) && local && !later(cx.ssa, s2)) || acc {
                    cx.ssa.op_mut(o).set_operand(0, s2);
                    cx.ssa.op_mut(o).set_operand(1, s1);
                }
            }
        }
    }

    type IntWidth = Bits<64>;
    /// xmm 放 128 位向量
    type FloatWidth = Bits<128>;
    /// `x86.cfi`：先 `.cfi_def_cfa_offset`，再各寄存器的 `.cfi_offset`（xmm 为 17–32）
    fn frame_info(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, cfa: i64, saves: &[(RegClass, u8, i64)]) {
        if !self.unwind {
            return;
        }
        cx.put(c, &x86::Cfi { kind: x86::Cfi::DEF_CFA_OFFSET, reg: 7, offset: cfa, ..Default::default() });
        for &(class, r, offset) in saves {
            let reg = match class {
                RegClass::Int => DWARF_GPR[usize::from(r & 15)],
                _ => 17 + u16::from(r),
            };
            cx.put(c, &x86::Cfi { kind: x86::Cfi::OFFSET, reg, offset, ..Default::default() });
        }
    }

    fn regs(&self, ctx: &Context, with_fp: bool) -> RegFile {
        let mut callee = vec![3, 12, 13, 14, 15];
        if with_fp {
            callee.push(RBP);
        }
        RegFile {
            classes: vec![
                ClassRegs { class: RegClass::Int, caller: vec![0, 1, 2, 6, 7, 8, 9, 10, 11], callee, sink: None, ty: Gpr::q(0).ty(ctx) },
                ClassRegs { class: RegClass::Float, caller: (0..16).collect(), callee: Vec::new(), sink: None, ty: Vreg::new(VecWidth::X, 0).ty(ctx) },
            ],
            sp: RSP,
            fp: RBP,
            lr: None,
        }
    }

    fn roles(&self) -> &Roles {
        &self.roles
    }

    fn reg_of(&self, ctx: &Context, t: Ty) -> Option<(RegClass, Option<u8>)> {
        reg_of(ctx, t)
    }

    /// 保留位宽（`Gpr`）、宽度与元素类型（`Vreg`）
    fn assign(&self, ctx: &Context, t: Ty, n: u8) -> Ty {
        if let Ok(g) = Gpr::from_type(ctx, t) {
            return Gpr { num: Some(n), ..g }.ty(ctx);
        }
        if let Ok(v) = Vreg::from_type(ctx, t) {
            return Vreg { num: Some(n), ..v }.ty(ctx);
        }
        t
    }

    fn mv(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, src: ValueId, dst: u8) -> ValueId {
        let ctx = cx.ssa.ctx();
        match reg_of(ctx, cx.ssa.value(src).ty()) {
            Some((RegClass::Float, _)) => cx.val(c, &x86::MovapsRr { src1: src, dst: Vreg::new(VecWidth::X, dst), ..Default::default() }),
            _ => cx.val(c, &x86::MovRr { src, rd: Gpr::q(dst), ..Default::default() }),
        }
    }

    fn load(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, ty: Ty, base: ValueId, off: i64, rd: u8) -> ValueId {
        let ctx = cx.ssa.ctx();
        match reg_of(ctx, ty) {
            Some((RegClass::Float, _)) => cx.val(c, &x86::MovupsRm { base: Some(base), index: None, addr: disp(off), dst: Vreg::new(VecWidth::X, rd), ..Default::default() }),
            _ => cx.val(c, &x86::MovRm { base: Some(base), addr: disp(off), rd: Gpr::q(rd), ..Default::default() }),
        }
    }

    fn store(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, v: ValueId, base: ValueId, off: i64) {
        let ctx = cx.ssa.ctx();
        match reg_of(ctx, cx.ssa.value(v).ty()) {
            Some((RegClass::Float, _)) => cx.put(c, &x86::MovupsMr { src1: v, base: Some(base), index: None, addr: disp(off), ..Default::default() }),
            _ => cx.put(c, &x86::MovMr { base: Some(base), addr: disp(off), src: v, size: Size::Q, ..Default::default() }),
        };
    }

    /// `lea rd, [base + v]`（位移 32 位；不改条件标志）
    fn add_const(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, base: ValueId, v: i64, rd: u8) -> ValueId {
        cx.val(c, &x86::LeaRm { base: Some(base), index: None, addr: disp(v), width: x86::OpWidth::W64, dst: Gpr::q(rd), ..Default::default() })
    }

    fn jump(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, dest: BlockId, fall: bool) {
        if fall {
            cx.put(c, &x86::Fallthrough { dest, dest_args: Vec::new(), ..Default::default() });
        } else {
            cx.put(c, &x86::JmpRel32 { dest, dest_args: Vec::new(), ..Default::default() });
        }
    }

    /// `call` 压的返回地址
    fn entry_pushed(&self) -> i64 {
        8
    }
}
