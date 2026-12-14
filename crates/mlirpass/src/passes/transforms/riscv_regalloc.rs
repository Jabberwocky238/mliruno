//! `RiscvRegAlloc`：riscv 方言的寄存器分配与栈帧，跑在选指令（[`LlvmToRiscv`](crate::LlvmToRiscv)、
//! [`ArithToRiscv`](crate::ArithToRiscv)）之后。RV64（LP64D，[`RiscvRegAlloc::rv64`]）与 RV32（ilp32d，[`RiscvRegAlloc::rv32`]）
//! 只差在整数的存取（`ld` / `sd` 与 `lw` / `sw`）和常量的拼法（`addiw` 与 `addi`）；溢出槽一律 8 字节（RV32 上 `f64` 也要 8 字节）。
//! 步骤见 `regalloc.rs`（分配交给 regalloc2）；这里是 riscv 的寄存器表、op 角色与发射：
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
//! - [`RiscvRegAlloc::const_pool`]：模块级常量池，见 `riscv_pool.rs`。
//!
//! 另有两个裸机约定的选项（缺省关；docc 的 CCU 标量核两个都开）：
//! - [`RiscvRegAlloc::single_float`]：只有 F 没有 D：浮点的拷贝、溢出用 `fsgnj.s` / `flw` / `fsw`。
//! - [`RiscvRegAlloc::caller_saved_only`]：没有被调用者保存的寄存器（`s0`–`s11`、`fs*` 全按调用者保存分配，序言不保存）。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, IntoStatic, OpId, RegionId, Type, ValueId};
use mlirformat::dialects::riscv::{self, Fpr, Gpr, Hi20, Lo12};
use mlirformat::{At, Exec, SsaCfg};
use regalloc2::RegClass;

use super::machine::{MachineOp, Roles};
use super::regalloc::{self, ClassRegs, Cursor, Cx, Isa, RegFile};
use super::riscv_pool;
use crate::{Pass, PassCx, PassError};

/// riscv 的寄存器分配与栈帧
pub struct RiscvRegAlloc {
    rv32: bool,
    fpr_spill: bool,
    pool: Vec<u8>,
    fast: bool,
    single: bool,
    caller_only: bool,
}

impl Default for RiscvRegAlloc {
    /// RV64
    fn default() -> Self {
        Self::rv64()
    }
}

impl RiscvRegAlloc {
    /// RV64（同 [`RiscvRegAlloc::rv64`]）
    pub fn new() -> Self {
        Self::rv64()
    }

    /// RV64，LP64D
    pub fn rv64() -> Self {
        Self { rv32: false, fpr_spill: false, pool: Vec::new(), fast: false, single: false, caller_only: false }
    }

    /// RV32，ilp32d
    pub fn rv32() -> Self {
        Self { rv32: true, fpr_spill: false, pool: Vec::new(), fast: false, single: false, caller_only: false }
    }

    /// 整数溢出槽放进函数没用到的浮点寄存器（要有 F；RV64 要有 D）
    pub fn fpr_spill(mut self, on: bool) -> Self {
        self.fpr_spill = on;
        self
    }

    /// 用 regalloc2 的 Fastalloc（O0：编译快、产物差些）；缺省用 Ion（O1 及以上）
    pub fn fast(mut self, on: bool) -> Self {
        self.fast = on;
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

    /// 模块级常量池的基址寄存器（如 `gp`、`tp` 即 `[3, 4]`；空为不用池）。这些寄存器整个模块里归池用
    pub fn const_pool(mut self, bases: &[u8]) -> Self {
        self.pool = bases.to_vec();
        self
    }
}

impl Pass for RiscvRegAlloc {
    fn name(&self) -> &str {
        "riscv-regalloc"
    }

    /// 逐函数分配（含分支松弛），函数间互不依赖：与前面的调度合成一组，按函数并行。常量池是模块级的（池在模块里、
    /// 基址寄存器整个模块共用），打开时不按函数
    fn per_function(&self) -> bool {
        self.pool.is_empty()
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        if !self.pool.is_empty() {
            riscv_pool::run(ssa, cx.dialects(), op, &self.pool, self.rv32).map_err(|e| PassError::new(self.name(), e))?;
        }
        regalloc::run(ssa, cx.dialects(), op, &Riscv::new(self), self.fast).map_err(|e| PassError::new(self.name(), e))?;
        relax_branches(ssa, cx.dialects(), op);
        Ok(())
    }
}

/// 每条 op 至多几个字节（`call` 是 `auipc` + `jalr`）：估块的位置只要上界
const OP_BYTES: i64 = 8;
/// 条件跳转的位移范围 ±4 KiB
const BRANCH_RANGE: i64 = 4096;

/// 条件跳转的目标可能超出 ±4 KiB 时改成反着跳过一块、那块里 `j` 到目标（±1 MiB）：块的位置按每条 op
/// [`OP_BYTES`] 估上界，改一条就重新估，直到都放得下
fn relax_branches(ssa: &mut SsaCfg<'_>, dialects: &mlirformat::Dialects, op: OpId) {
    let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).name() == "func.func").collect();
    for f in funcs {
        let region = ssa.op(f).region(0);
        loop {
            let blocks = ssa.region(region).blocks().to_vec();
            let mut start = alloc::collections::BTreeMap::new();
            let mut at = 0i64;
            for &b in &blocks {
                start.insert(b, at);
                at += OP_BYTES * ssa.block(b).ops().count() as i64;
            }
            let far = blocks.iter().enumerate().find_map(|(i, &b)| {
                let t = ssa.block(b).ops().last()?;
                let bc = ssa.op(t).get::<riscv::Bcond>()?;
                let here = start[&b] + OP_BYTES * (ssa.block(b).ops().count() as i64 - 1);
                ((start[&bc.dest] - here).abs() >= BRANCH_RANGE - OP_BYTES).then_some((i, t, bc))
            });
            let Some((i, t, bc)) = far else { break };
            let hop = ssa.region_mut(region).insert_block(i + 1);
            let mut cx = Cx::new(ssa, dialects);
            cx.put(&mut Cursor { at: At::End(hop) }, &riscv::J { dest: bc.dest, dest_args: Vec::new() });
            let flipped = riscv::Bcond { cond: bc.cond ^ 1, dest: bc.fall, dest_args: bc.fall_args.clone(), fall: hop, fall_args: Vec::new(), ..bc };
            // 同一个 op 换属性与后继，不会失败
            let _ = ssa.op_mut(t).update(&flipped);
        }
    }
}

/// 值的寄存器：类与物理编号（`None` 为虚拟）
pub(super) fn reg_of(t: &Type<'_>) -> Option<(RegClass, Option<u8>)> {
    if let Ok(g) = Gpr::try_from(t) {
        return Some((RegClass::Int, g.num));
    }
    Fpr::try_from(t).ok().map(|f| (RegClass::Float, f.num))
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

/// `t6 = v`（|v| < 2^31）：`lui` + `addiw`（RV32 为 `addi`）
fn li(cx: &mut Cx<'_, '_>, c: &mut Cursor, v: i64, rv32: bool) -> ValueId {
    let lo = (v << 52) >> 52;
    let hi = ((v - lo) >> 12) & 0xF_FFFF;
    let mut r = cx.val(c, &riscv::Lui { rd: Gpr::x(ADDR), imm: Hi20::Imm(hi) });
    if lo != 0 && rv32 {
        r = cx.val(c, &riscv::Addi { rs1: r, rd: Gpr::x(ADDR), imm: Lo12::Imm(lo) });
    } else if lo != 0 {
        r = cx.val(c, &riscv::Addiw { rs1: r, rd: Gpr::x(ADDR), imm: Lo12::Imm(lo) });
    }
    r
}

/// riscv 的发射与 op 角色表
struct Riscv {
    roles: Roles,
    rv32: bool,
    fpr_spill: bool,
    single: bool,
    caller_only: bool,
}

impl Riscv {
    fn new(o: &RiscvRegAlloc) -> Self {
        let mut roles = Roles::default();
        roles.add::<riscv::Addi>().add::<riscv::FsgnjD>().add::<riscv::FsgnjS>().add::<riscv::Add>();
        roles.add::<riscv::Call>().add::<riscv::Jalr>().add::<riscv::Jr>().add::<riscv::Bcond>().add::<riscv::Fallthrough>();
        roles.add::<riscv::Lb>().add::<riscv::Lbu>().add::<riscv::Lh>().add::<riscv::Lhu>().add::<riscv::Lw>().add::<riscv::Lwu>().add::<riscv::Ld>().add::<riscv::Flw>().add::<riscv::Fld>().add::<riscv::Sb>().add::<riscv::Sh>().add::<riscv::Sw>().add::<riscv::Sd>().add::<riscv::Fsw>().add::<riscv::Fsd>();
        Self { roles, rv32: o.rv32, fpr_spill: o.fpr_spill, single: o.single, caller_only: o.caller_only }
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
    fn copy_src(&self) -> Option<ValueId> {
        matches!(self.imm, Lo12::Imm(0)).then_some(self.rs1)
    }

    fn sp_offset(&self, _: &SsaCfg<'_>, _: ValueId) -> Option<i64> {
        imm(&self.imm)
    }
}

/// `fsgnj.d rd, rs, rs` 是拷贝
impl<'a> MachineOp<'a> for riscv::FsgnjD {
    fn copy_src(&self) -> Option<ValueId> {
        (self.rs1 == self.rs2).then_some(self.rs1)
    }
}

/// `add sp, k`（`k` 是常量）
impl<'a> MachineOp<'a> for riscv::Add {
    fn sp_offset(&self, ssa: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        const_of(ssa, if self.rs1 == sp { self.rs2 } else { self.rs1 })
    }
}

impl<'a> MachineOp<'a> for riscv::Call {
    fn is_call(&self) -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for riscv::Jalr {
    fn is_call(&self) -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for riscv::Jr {
    fn is_ret(&self) -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for riscv::Bcond {
    fn fall(&self) -> Option<usize> {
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
    fn fall(&self) -> Option<usize> {
        Some(0)
    }
}

impl<'a> MachineOp<'a> for riscv::Lb {
    fn sp_offset(&self, _: &SsaCfg<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Lbu {
    fn sp_offset(&self, _: &SsaCfg<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Lh {
    fn sp_offset(&self, _: &SsaCfg<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Lhu {
    fn sp_offset(&self, _: &SsaCfg<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Lw {
    fn sp_offset(&self, _: &SsaCfg<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Lwu {
    fn sp_offset(&self, _: &SsaCfg<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Ld {
    fn sp_offset(&self, _: &SsaCfg<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Flw {
    fn sp_offset(&self, _: &SsaCfg<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Fld {
    fn sp_offset(&self, _: &SsaCfg<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Sb {
    fn sp_offset(&self, _: &SsaCfg<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Sh {
    fn sp_offset(&self, _: &SsaCfg<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Sw {
    fn sp_offset(&self, _: &SsaCfg<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Sd {
    fn sp_offset(&self, _: &SsaCfg<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Fsw {
    fn sp_offset(&self, _: &SsaCfg<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

/// `fsgnj.s rd, rs, rs` 是拷贝
impl<'a> MachineOp<'a> for riscv::FsgnjS {
    fn copy_src(&self) -> Option<ValueId> {
        (self.rs1 == self.rs2).then_some(self.rs1)
    }
}

impl<'a> MachineOp<'a> for riscv::Fsd {
    fn sp_offset(&self, _: &SsaCfg<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl Isa for Riscv {
    fn regs(&self, with_fp: bool) -> RegFile {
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
                ClassRegs { class: RegClass::Int, caller, callee, sink: Some(0), ty: Gpr::x(0).into() },
                ClassRegs { class: RegClass::Float, caller: fcaller, callee: fcallee, sink: None, ty: Fpr::f(0).into() },
            ],
            sp: SP,
            fp: 8,
            lr: Some(1),
        }
    }

    fn roles(&self) -> &Roles {
        &self.roles
    }

    fn reg_of(&self, t: &Type<'_>) -> Option<(RegClass, Option<u8>)> {
        reg_of(t)
    }

    fn assign(&self, t: &Type<'_>, n: u8) -> Type<'static> {
        match reg_of(t) {
            Some((RegClass::Float, _)) => Fpr::f(n).into(),
            Some(_) => Gpr::x(n).into(),
            None => t.clone().into_static(),
        }
    }

    /// `auipc` 在每个使用者前重算
    fn prepare(&self, cx: &mut Cx<'_, '_>, region: RegionId) {
        let ops: Vec<OpId> = cx.ssa.region(region).blocks().iter().flat_map(|&b| cx.ssa.block(b).ops()).filter(|&o| cx.ssa.op(o).name() == "riscv.auipc").collect();
        for a in ops {
            let Some(op) = cx.ssa.op(a).get::<riscv::Auipc>() else { continue };
            let v = cx.ssa.op(a).result(0);
            let mut users: Vec<OpId> = cx.ssa.value(v).uses().iter().map(|u| u.op).collect();
            users.dedup();
            for u in users {
                let mut c = Cursor { at: At::Before(u) };
                let nv = cx.val(&mut c, &riscv::Auipc { rd: Gpr::x(AUIPC), imm: op.imm.clone() });
                cx.ssa.value_mut(v).replace_uses_if(nv, |x| x.op == u);
            }
            cx.ssa.op_mut(a).erase();
        }
    }

    fn mv(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, src: ValueId, dst: u8) -> ValueId {
        match reg_of(cx.ssa.value(src).ty()) {
            Some((RegClass::Float, _)) if self.single => cx.val(c, &riscv::FsgnjS { rs1: src, rs2: src, rd: Fpr::f(dst) }),
            Some((RegClass::Float, _)) => cx.val(c, &riscv::FsgnjD { rs1: src, rs2: src, rd: Fpr::f(dst) }),
            _ => cx.val(c, &riscv::Addi { rs1: src, rd: Gpr::x(dst), imm: Lo12::Imm(0) }),
        }
    }

    fn load(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, ty: &Type<'_>, base: ValueId, off: i64, rd: u8) -> ValueId {
        let (base, off) = self.addr(cx, c, base, off);
        match reg_of(ty) {
            Some((RegClass::Float, _)) if self.single => cx.val(c, &riscv::Flw { rs1: base, rd: Fpr::f(rd), offset: Lo12::Imm(off) }),
            Some((RegClass::Float, _)) => cx.val(c, &riscv::Fld { rs1: base, rd: Fpr::f(rd), offset: Lo12::Imm(off) }),
            _ if self.rv32 => cx.val(c, &riscv::Lw { rs1: base, rd: Gpr::x(rd), offset: Lo12::Imm(off) }),
            _ => cx.val(c, &riscv::Ld { rs1: base, rd: Gpr::x(rd), offset: Lo12::Imm(off) }),
        }
    }

    fn store(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, v: ValueId, base: ValueId, off: i64) {
        let (base, off) = self.addr(cx, c, base, off);
        match reg_of(cx.ssa.value(v).ty()) {
            Some((RegClass::Float, _)) if self.single => cx.put(c, &riscv::Fsw { data: v, rs1: base, offset: Lo12::Imm(off) }),
            Some((RegClass::Float, _)) => cx.put(c, &riscv::Fsd { data: v, rs1: base, offset: Lo12::Imm(off) }),
            _ if self.rv32 => cx.put(c, &riscv::Sw { data: v, rs1: base, offset: Lo12::Imm(off) }),
            _ => cx.put(c, &riscv::Sd { data: v, rs1: base, offset: Lo12::Imm(off) }),
        };
    }

    fn add_const(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, base: ValueId, v: i64, rd: u8) -> ValueId {
        if fits12(v) {
            cx.val(c, &riscv::Addi { rs1: base, rd: Gpr::x(rd), imm: Lo12::Imm(v) })
        } else {
            let k = li(cx, c, v, self.rv32);
            cx.val(c, &riscv::Add { rs1: base, rs2: k, rd: Gpr::x(rd) })
        }
    }

    fn jump(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, dest: BlockId, fall: bool) {
        if fall {
            cx.put(c, &riscv::Fallthrough { dest, dest_args: Vec::new() });
        } else {
            cx.put(c, &riscv::J { dest, dest_args: Vec::new() });
        }
    }

    fn spill_class(&self) -> Option<RegClass> {
        self.fpr_spill.then_some(RegClass::Float)
    }

    /// 整数 ↔ 浮点寄存器的位拷贝：`fmv.w.x` / `fmv.x.w`（RV64 为 `fmv.d.x` / `fmv.x.d`）
    fn cross_mv(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, src: ValueId, ty: &Type<'_>, dst: u8) -> ValueId {
        match reg_of(ty) {
            Some((RegClass::Float, _)) if self.rv32 => cx.val(c, &riscv::FmvWX { rs1: src, rd: Fpr::f(dst), ..Default::default() }),
            Some((RegClass::Float, _)) => cx.val(c, &riscv::FmvDX { rs1: src, rd: Fpr::f(dst), ..Default::default() }),
            _ if self.rv32 => cx.val(c, &riscv::FmvXW { rs1: src, rd: Gpr::x(dst), ..Default::default() }),
            _ => cx.val(c, &riscv::FmvXD { rs1: src, rd: Gpr::x(dst), ..Default::default() }),
        }
    }
}

/// `v` 若是由 `x0` 起算的常量（`addi` / `addiw` / `lui` / `slli` 链），它的值
pub(super) fn const_of(ssa: &SsaCfg<'_>, v: ValueId) -> Option<i64> {
    let Some(o) = ssa.value(v).defining_op() else {
        return (reg_of(ssa.value(v).ty()) == Some((RegClass::Int, Some(0)))).then_some(0);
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
        return Some(const_of(ssa, a.rs1)? << a.shamt);
    }
    if let Some(a) = ssa.op(o).get::<riscv::SlliRv32>() {
        return Some(i64::from((const_of(ssa, a.rs1)? << a.shamt) as i32));
    }
    None
}
