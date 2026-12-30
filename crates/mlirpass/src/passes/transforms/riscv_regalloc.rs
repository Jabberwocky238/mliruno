//! `RiscvRegAlloc`：riscv 方言的寄存器分配与栈帧，跑在选指令（[`LlvmToRiscv`](crate::LlvmToRiscv)、
//! [`ArithToRiscv`](crate::ArithToRiscv)）之后。RV64（LP64D，`RiscvRegAlloc::<Rv64>`）与 RV32（ilp32d，`RiscvRegAlloc::<Rv32>`）
//! 只差在整数的存取（`ld` / `sd` 与 `lw` / `sw`）和常量的拼法（`addiw` 与 `addi`）；溢出槽一律 8 字节（RV32 上 `f64` 也要 8 字节）。
//! 步骤见 `regalloc.rs`（分配交给 unoalloc）；这里是 riscv 的寄存器表、op 角色与发射：
//!
//! - 预处理：`auipc` 在每个使用者前重算一份（结果放 `t3`），`%pcrel_lo` 配对的是紧挨着的那份；原来的删掉。
//! - 可分配：调用者保存的 `a*`、`t0`–`t2`、`t4`、`t5`、`ra`（先用），被调用者保存的 `s1`–`s11`（不作帧指针时还有 `s0`）；
//!   浮点 `ft*`、`fa*` 先用，`fs*` 次之。没人用的整数结果直接写 `x0`。
//! - 保留不分配：`x0`、`sp`、`gp`、`tp`、`t3`（`auipc`）、`t6`（大偏移地址），有帧对象时的 `s0`。
//! - 拷贝是 `addi rd, rs, 0` / `fsgnj.d`；调用是 `call` / `jalr`，返回是 `jr`；跳转经 `j` / `fallthrough` / `bcond`（落空是第 1 个后继）。
//!
//! 偏移放不进 12 位时，用 `t6` 现算地址。分配之后，目标可能超出 ±4 KiB 的条件跳转改成反着跳过一条 `j`（[`relax_branches`]）。
//!
//! 两个可选项（缺省都关，给 docc 这类常量多、几乎不用浮点的代码）：
//! - [`RiscvRegAlloc::fpr_spill`]：整数溢出槽放进函数没用到的浮点寄存器（`fmv.w.x` / `fmv.x.w`，RV64 为 `.d`），
//!   不读写内存；不含调用的函数先用调用者保存的，含调用的只用被调用者保存的（序言里保存）。
//!
//! 另有两个裸机约定的选项（缺省关；docc 的 CCU 标量核两个都开）：
//! - [`RiscvRegAlloc::single_float`]：只有 F 没有 D：浮点的拷贝、溢出用 `fsgnj.s` / `flw` / `fsw`。
//! - [`RiscvRegAlloc::caller_saved_only`]：没有被调用者保存的寄存器（`s0`–`s11`、`fs*` 全按调用者保存分配，序言不保存）。

use mlirformat::Reg;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::marker::PhantomData;

use functable::Executor;
use mlircontext::{BlockId, OpId, RegionId, Ty, ValueId, Context};
use mlirformat::dialects::riscv::{self, Fpr, Gpr, Hi20, Lo12, Rv64};
use mlircontext::{At, StaticSingleAssignment};
use unoalloc::RegClass;

use crate::behaviors::{MachineOp, Roles};
use super::pre_regalloc::PreRegAllocStep;
use super::regalloc::{self, ClassRegs, Config, Cursor, Cx, Isa, RegFile};
use super::riscv_pool;
use super::target_pass::{Step, finish};
use crate::passes::RvXlen;
use crate::{Pass, PassCx, PassError};

/// riscv 的寄存器分配与栈帧；XLEN 是类型参数（[`Rv64`] / [`Rv32`]，SPEC 12.20.2）
pub struct RiscvRegAlloc<X = Rv64> {
    xlen: PhantomData<fn() -> X>,
    unwind: bool,
    fpr_spill: bool,
    pool: Vec<u8>,
    fast: bool,
    single: bool,
    caller_only: bool,
}

impl<X> Default for RiscvRegAlloc<X> {
    fn default() -> Self {
        Self::new()
    }
}

impl<X> RiscvRegAlloc<X> {
    /// `RiscvRegAlloc::<Rv64>::new()`（LP64D）/ `RiscvRegAlloc::<Rv32>::new()`（ilp32d）
    pub fn new() -> Self {
        Self { xlen: PhantomData, unwind: false, fpr_spill: false, pool: Vec::new(), fast: false, single: false, caller_only: false }
    }

    /// 整数溢出槽放进函数没用到的浮点寄存器（要有 F；RV64 要有 D）
    pub fn fpr_spill(mut self, on: bool) -> Self {
        self.fpr_spill = on;
        self
    }

    /// 用 unoalloc 的 Fastalloc（O0：编译快、产物差些）；缺省用 Ion（O1 及以上）
    pub fn fast(mut self, on: bool) -> Self {
        self.fast = on;
        self
    }

    /// 出展开信息：序言之后放上调用帧信息（`riscv.cfi`，目标文件写进 `.eh_frame`）；缺省不出
    pub fn unwind_tables(mut self, on: bool) -> Self {
        self.unwind = on;
        self
    }

    /// 只有 F（单精度）没有 D：浮点寄存器的拷贝、溢出、读回用 `fsgnj.s` / `fsw` / `flw`
    pub fn single_float(mut self, on: bool) -> Self {
        self.single = on;
        self
    }

    /// 没有被调用者保存的寄存器：全部按调用者保存分配（裸机、只有一个入口、互调只在生成的代码里）
    pub fn caller_saved_only(mut self, on: bool) -> Self {
        self.caller_only = on;
        self
    }

    /// 模块级常量池的基址寄存器（如 `gp`、`tp` 即 `[3, 4]`；空为不用池）。这些寄存器整个模块里归池用。拆开的流水线里是 [`RiscvConstPool`](super::RiscvConstPool)
    pub fn const_pool(mut self, bases: &[u8]) -> Self {
        self.pool = bases.to_vec();
        self
    }
}

impl<X: RvXlen> Config for RiscvRegAlloc<X> {
    type Isa = Riscv<X>;

    fn isa(&self) -> Riscv<X> {
        Riscv::new(self)
    }

    fn is_fast(&self) -> bool {
        self.fast
    }

    fn allocate(&self, (exec, cx): (&(impl Executor + Sync), PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), String> {
        regalloc::run(exec, ssa, cx.dialects(), op, &self.isa(), self.fast)?;
        relax_branches(ssa, cx.dialects(), op);
        Ok(())
    }
}

impl<X: RvXlen, E: Executor + Sync> Pass<E> for RiscvRegAlloc<X> {
    fn name(&self) -> &str {
        "riscv-regalloc"
    }

    /// 逐函数分配（含分支松弛），函数间互不依赖：与前面的调度合成一组，按函数并行。常量池是模块级的（池在模块里、
    /// 基址寄存器整个模块共用），打开时不按函数
    fn per_function(&self) -> bool {
        self.pool.is_empty()
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        if !self.pool.is_empty() {
            riscv_pool::run::<X>(ssa, cx.dialects(), op, &self.pool).map_err(|e| PassError::new(Pass::<E>::name(self), e))?;
        }
        PreRegAllocStep::run((exec, cx), ssa, op, self).and_then(|()| self.allocate((exec, cx), ssa, op)).map_err(|e| PassError::new(Pass::<E>::name(self), e))?;
        finish(ssa, op);
        Ok(())
    }
}

/// 每条 op 至多几个字节（`call` 是 `auipc` + `jalr`）：估块的位置只要上界
const OP_BYTES: i64 = 8;
/// 条件跳转的位移范围 ±4 KiB
const BRANCH_RANGE: i64 = 4096;

/// 条件跳转的目标可能超出 ±4 KiB 时改成反着跳过一块、那块里 `j` 到目标（±1 MiB）：块的位置按每条 op
/// [`OP_BYTES`] 估上界，把超出的都改掉再重新估，直到都放得下（改了只会让别的更远，所以改哪些与次序无关）
fn relax_branches(ssa: &mut StaticSingleAssignment<'_>, dialects: &mlirformat::Dialects, op: OpId) {
    for f in regalloc::funcs(ssa, op) {
        let region = ssa.op(f).regions()[0];
        loop {
            let blocks = ssa.region(region).blocks().to_vec();
            let mut start = alloc::collections::BTreeMap::new();
            let mut at = 0i64;
            for &b in &blocks {
                start.insert(b, at);
                at += OP_BYTES * ssa.block(b).ops().count() as i64;
            }
            let far: Vec<(usize, OpId, riscv::Bcond)> = blocks
                .iter()
                .enumerate()
                .filter_map(|(i, &b)| {
                    let t = ssa.block(b).last_op()?;
                    let bc = ssa.op(t).get::<riscv::Bcond>()?;
                    let here = start[&b] + OP_BYTES * (ssa.block(b).ops().count() as i64 - 1);
                    ((start[&bc.dest] - here).abs() >= BRANCH_RANGE - OP_BYTES).then_some((i, t, bc))
                })
                .collect();
            if far.is_empty() {
                break;
            }
            // 从后往前插块，前面的下标不变
            for (i, t, bc) in far.into_iter().rev() {
                let hop = ssa.region_mut(region).insert_block(i + 1);
                let mut cx = Cx::new(ssa, dialects);
                cx.put(&mut Cursor { at: At::End(hop) }, &riscv::J { dest: bc.dest, dest_args: Vec::new(), ..Default::default() });
                let flipped = riscv::Bcond { cond: bc.cond ^ 1, dest: bc.fall, dest_args: bc.fall_args.clone(), fall: hop, fall_args: Vec::new(), ..bc };
                // 同一个 op 换属性与后继，不会失败
                let _ = ssa.op_mut(t).update(&flipped);
            }
        }
    }
}

/// 值的寄存器：类与物理编号（`None` 为虚拟）
pub(super) fn reg_of(ctx: &Context, t: Ty) -> Option<(RegClass, Option<u8>)> {
    if let Ok(g) = Gpr::from_type(ctx, t) {
        return Some((RegClass::Int, g.num));
    }
    Fpr::from_type(ctx, t).ok().map(|f| (RegClass::Float, f.num))
}

/// 立即数 / 偏移（`%lo` 等符号的为 `None`）
fn imm(l: &Lo12) -> Option<i64> {
    match l {
        Lo12::Imm(v) => Some(*v),
        _ => None,
    }
}

/// 12 位有符号立即数放得下
const fn fits12(v: i64) -> bool {
    -2048 <= v && v < 2048
}

const SP: u8 = 2;
/// 大偏移现算地址用的寄存器（t6）
const ADDR: u8 = 31;
/// `auipc` 重算用的寄存器（t3）
const AUIPC: u8 = 28;

/// `t6 = v`（|v| < 2^31）：`lui` + `addiw`（RV32 为 `addi`，见 [`RvXlen::add_imm_word`]）
fn li<X: RvXlen>(cx: &mut Cx<'_, '_>, c: &mut Cursor, v: i64) -> ValueId {
    let lo = (v << 52) >> 52;
    let hi = ((v - lo) >> 12) & 0xF_FFFF;
    let mut r = cx.val(c, &riscv::Lui { rd: Gpr::x(ADDR), imm: Hi20::Imm(hi), ..Default::default() });
    if lo != 0 {
        r = cx.val(c, &X::add_imm_word(r, Gpr::x(ADDR), Lo12::Imm(lo)));
    }
    r
}

/// riscv 的发射与 op 角色表
pub(super) struct Riscv<X> {
    xlen: PhantomData<fn() -> X>,
    /// 出调用帧信息（[`RiscvRegAlloc::unwind_tables`]）
    unwind: bool,
    roles: Roles,
    fpr_spill: bool,
    single: bool,
    caller_only: bool,
}

/// riscv 认拷贝的事实表（分配前调度用）：`addi rd, rs, 0`、`fsgnj.d / .s rd, rs, rs`
pub(super) fn copy_roles() -> Roles {
    let mut roles = Roles::default();
    roles.add::<riscv::Addi>().add::<riscv::FsgnjD>().add::<riscv::FsgnjS>();
    roles
}

impl<X: RvXlen> Riscv<X> {
    fn new(o: &RiscvRegAlloc<X>) -> Self {
        let mut roles = Roles::default();
        roles.add::<riscv::Addi>().add::<riscv::FsgnjD>().add::<riscv::FsgnjS>().add::<riscv::Add>();
        roles.add::<riscv::Call>().add::<riscv::Jalr>().add::<riscv::Jr>().add::<riscv::Bcond>().add::<riscv::Fallthrough>().add::<riscv::Invoke>();
        roles.add::<riscv::Lb>().add::<riscv::Lbu>().add::<riscv::Lh>().add::<riscv::Lhu>().add::<riscv::Lw>().add::<riscv::Lwu>().add::<riscv::Ld>().add::<riscv::Flw>().add::<riscv::Fld>().add::<riscv::Sb>().add::<riscv::Sh>().add::<riscv::Sw>().add::<riscv::Sd>().add::<riscv::Fsw>().add::<riscv::Fsd>();
        Self { xlen: PhantomData, unwind: o.unwind, roles, fpr_spill: o.fpr_spill, single: o.single, caller_only: o.caller_only }
    }

    /// （基址, 12 位偏移）：放不进时用 t6 现算
    fn addr(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, base: ValueId, off: i64) -> (ValueId, i64) {
        if fits12(off) {
            return (base, off);
        }
        (self.add_const(cx, c, base, off, ADDR), 0)
    }
}

/// `addi rd, rs, 0` 是拷贝；`addi` 的立即数是相对 sp 的偏移
impl<'a> MachineOp<'a> for riscv::Addi {
    const COPY_SRC: Option<fn(&Self) -> Option<ValueId>> = Some(|op| matches!(op.imm, Lo12::Imm(0)).then_some(op.rs1));

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.imm)
    }
}

/// `fsgnj.d rd, rs, rs` 是拷贝
impl<'a> MachineOp<'a> for riscv::FsgnjD {
    const COPY_SRC: Option<fn(&Self) -> Option<ValueId>> = Some(|op| (op.rs1 == op.rs2).then_some(op.rs1));
}

/// `add sp, k`（`k` 是常量）
impl<'a> MachineOp<'a> for riscv::Add {
    fn sp_offset(&self, ssa: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        const_of(ssa, if self.rs1 == sp { self.rs2 } else { self.rs1 })
    }
}

/// 调用并终结本块：正常返回落空到第 0 个后继
impl<'a> MachineOp<'a> for riscv::Invoke {
    fn is_call() -> bool {
        true
    }

    fn fall() -> Option<usize> {
        Some(0)
    }
}

impl<'a> MachineOp<'a> for riscv::Call {
    fn is_call() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for riscv::Jalr {
    fn is_call() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for riscv::Jr {
    fn is_ret() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for riscv::Bcond {
    fn fall() -> Option<usize> {
        Some(1)
    }

    /// eq↔ne、lt↔ge、ltu↔geu：funct3 最低位取反
    fn inverted(&self) -> Option<Self> {
        let mut b = self.clone();
        b.cond ^= 1;
        core::mem::swap(&mut b.dest, &mut b.fall);
        core::mem::swap(&mut b.dest_args, &mut b.fall_args);
        Some(b)
    }
}

impl<'a> MachineOp<'a> for riscv::Fallthrough {
    fn fall() -> Option<usize> {
        Some(0)
    }
}

impl<'a> MachineOp<'a> for riscv::Lb {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Lbu {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Lh {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Lhu {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Lw {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Lwu {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Ld {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Flw {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Fld {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Sb {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Sh {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Sw {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Sd {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Fsw {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

/// `fsgnj.s rd, rs, rs` 是拷贝
impl<'a> MachineOp<'a> for riscv::FsgnjS {
    const COPY_SRC: Option<fn(&Self) -> Option<ValueId>> = Some(|op| (op.rs1 == op.rs2).then_some(op.rs1));
}

impl<'a> MachineOp<'a> for riscv::Fsd {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<X: RvXlen> Isa for Riscv<X> {
    type IntWidth = X::Width;
    /// 浮点寄存器按 D 的 64 位留槽（只有 F 时 32 位的值也放进 64 位的槽）
    type FloatWidth = unoalloc::Bits<64>;
    /// `riscv.cfi`：先 `.cfi_def_cfa_offset`，再各寄存器的 `.cfi_offset`（DWARF：x 为 0–31，f 为 32–63）
    fn unwind_info(&self) -> bool {
        self.unwind
    }

    fn frame_info(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, cfa: i64, saves: &[(RegClass, u8, i64)]) {
        if !self.unwind {
            return;
        }
        cx.put(c, &riscv::Cfi { kind: riscv::Cfi::DEF_CFA_OFFSET, reg: 2, offset: cfa, ..Default::default() });
        for &(class, r, offset) in saves {
            let reg = match class {
                RegClass::Int => u16::from(r),
                _ => 32 + u16::from(r),
            };
            cx.put(c, &riscv::Cfi { kind: riscv::Cfi::OFFSET, reg, offset, ..Default::default() });
        }
    }

    fn regs(&self, ctx: &Context, with_fp: bool) -> RegFile {
        let mut callee = vec![9, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27];
        if with_fp {
            callee.push(8);
        }
        let mut caller = vec![10, 11, 12, 13, 14, 15, 16, 17, 5, 6, 7, 29, 30, 1];
        let mut fcaller: Vec<u8> = (0..=7).chain(10..=17).chain(28..=31).collect();
        let mut fcallee = vec![8, 9, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27];
        if self.caller_only {
            caller.append(&mut callee);
            fcaller.append(&mut fcallee);
        }
        RegFile {
            classes: vec![
                ClassRegs { class: RegClass::Int, caller, callee, sink: Some(0), ty: Gpr::x(0).ty(ctx) },
                ClassRegs { class: RegClass::Float, caller: fcaller, callee: fcallee, sink: None, ty: Fpr::f(0).ty(ctx) },
            ],
            sp: SP,
            fp: 8,
            lr: Some(1),
        }
    }

    fn roles(&self) -> &Roles {
        &self.roles
    }

    fn reg_of(&self, ctx: &Context, t: Ty) -> Option<(RegClass, Option<u8>)> {
        reg_of(ctx, t)
    }

    fn assign(&self, ctx: &Context, t: Ty, n: u8) -> Ty {
        match reg_of(ctx, t) {
            Some((RegClass::Float, _)) => Fpr::f(n).ty(ctx),
            Some(_) => Gpr::x(n).ty(ctx),
            None => t.clone(),
        }
    }

    /// `auipc` 在每个使用者前重算
    fn prepare(&self, cx: &mut Cx<'_, '_>, region: RegionId) {
        let ops: Vec<OpId> = cx.ssa.region(region).blocks().iter().flat_map(|&b| cx.ssa.block(b).ops()).filter(|&o| cx.ssa.op(o).is::<riscv::Auipc>()).collect();
        for a in ops {
            let Some(op) = cx.ssa.op(a).get::<riscv::Auipc>() else { continue };
            let v = cx.ssa.op(a).results()[0];
            let mut users: Vec<OpId> = cx.ssa.value(v).uses().iter().map(|u| u.op).collect();
            users.dedup();
            for u in users {
                let mut c = Cursor { at: At::Before(u) };
                let nv = cx.val(&mut c, &riscv::Auipc { rd: Gpr::x(AUIPC), imm: op.imm.clone(), ..Default::default() });
                cx.ssa.value_mut(v).replace_uses_if(nv, |x| x.op == u);
            }
            cx.ssa.op_mut(a).erase();
        }
    }

    fn mv(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, src: ValueId, dst: u8) -> ValueId {
        let ctx = &cx.ssa.ctx().clone();
        match reg_of(ctx, cx.ssa.value(src).ty()) {
            Some((RegClass::Float, _)) if self.single => cx.val(c, &riscv::FsgnjS { rs1: src, rs2: src, rd: Fpr::f(dst), ..Default::default() }),
            Some((RegClass::Float, _)) => cx.val(c, &riscv::FsgnjD { rs1: src, rs2: src, rd: Fpr::f(dst), ..Default::default() }),
            _ => cx.val(c, &riscv::Addi { rs1: src, rd: Gpr::x(dst), imm: Lo12::Imm(0), ..Default::default() }),
        }
    }

    fn load(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, ty: Ty, base: ValueId, off: i64, rd: u8) -> ValueId {
        let ctx = &cx.ssa.ctx().clone();
        let (base, off) = self.addr(cx, c, base, off);
        match reg_of(ctx, ty) {
            Some((RegClass::Float, _)) if self.single => cx.val(c, &riscv::Flw { rs1: base, rd: Fpr::f(rd), offset: Lo12::Imm(off), ..Default::default() }),
            Some((RegClass::Float, _)) => cx.val(c, &riscv::Fld { rs1: base, rd: Fpr::f(rd), offset: Lo12::Imm(off), ..Default::default() }),
            _ => cx.val(c, &X::load_word(base, Gpr::x(rd), Lo12::Imm(off))),
        }
    }

    fn store(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, v: ValueId, base: ValueId, off: i64) {
        let ctx = &cx.ssa.ctx().clone();
        let (base, off) = self.addr(cx, c, base, off);
        match reg_of(ctx, cx.ssa.value(v).ty()) {
            Some((RegClass::Float, _)) if self.single => cx.put(c, &riscv::Fsw { data: v, rs1: base, offset: Lo12::Imm(off), ..Default::default() }),
            Some((RegClass::Float, _)) => cx.put(c, &riscv::Fsd { data: v, rs1: base, offset: Lo12::Imm(off), ..Default::default() }),
            _ => cx.put(c, &X::store_word(v, base, Lo12::Imm(off))),
        };
    }

    fn add_const(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, base: ValueId, v: i64, rd: u8) -> ValueId {
        if fits12(v) {
            cx.val(c, &riscv::Addi { rs1: base, rd: Gpr::x(rd), imm: Lo12::Imm(v), ..Default::default() })
        } else {
            let k = li::<X>(cx, c, v);
            cx.val(c, &riscv::Add { rs1: base, rs2: k, rd: Gpr::x(rd), ..Default::default() })
        }
    }

    fn jump(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, dest: BlockId, fall: bool) {
        if fall {
            cx.put(c, &riscv::Fallthrough { dest, dest_args: Vec::new(), ..Default::default() });
        } else {
            cx.put(c, &riscv::J { dest, dest_args: Vec::new(), ..Default::default() });
        }
    }

    fn spill_class(&self) -> Option<RegClass> {
        self.fpr_spill.then_some(RegClass::Float)
    }

    /// 整数 ↔ 浮点寄存器的位拷贝：`fmv.w.x` / `fmv.x.w`（RV64 为 `fmv.d.x` / `fmv.x.d`）
    fn cross_mv(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, src: ValueId, ty: Ty, dst: u8) -> ValueId {
        let ctx = &cx.ssa.ctx().clone();
        match reg_of(ctx, ty) {
            Some((RegClass::Float, _)) => cx.val(c, &X::mv_to_fp(src, Fpr::f(dst))),
            _ => cx.val(c, &X::mv_to_gp(src, Gpr::x(dst))),
        }
    }
}

/// `v` 若是由 `x0` 起算的常量（`addi` / `addiw` / `lui` / `slli` 链），它的值
pub(super) fn const_of(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<i64> {
    let ctx = ssa.ctx();
    let Some(o) = ssa.value(v).defining_op() else {
        return (reg_of(ctx, ssa.value(v).ty()) == Some((RegClass::Int, Some(0)))).then_some(0);
    };
    if let Some(a) = ssa.op(o).get::<riscv::Addi>() {
        return Some(const_of(ssa, a.rs1)? + imm(&a.imm)?);
    }
    if let Some(a) = ssa.op(o).get::<riscv::Addiw>() {
        return Some(i64::from((const_of(ssa, a.rs1)? + imm(&a.imm)?) as i32));
    }
    if let Some(a) = ssa.op(o).get::<riscv::Lui>() {
        let Hi20::Imm(h) = a.imm else { return None };
        return Some(i64::from((h << 12) as i32));
    }
    if let Some(a) = ssa.op(o).get::<riscv::Slli>() {
        return Some(const_of(ssa, a.rs1)? << a.shamt.0);
    }
    if let Some(a) = ssa.op(o).get::<riscv::SlliRv32>() {
        return Some(i64::from((const_of(ssa, a.rs1)? << a.shamt.0) as i32));
    }
    None
}
