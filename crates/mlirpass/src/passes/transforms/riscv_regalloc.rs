//! `RiscvRegAlloc`：riscv 方言（RV64，LP64D）的寄存器分配与栈帧，跑在 [`LlvmToRiscv`](crate::LlvmToRiscv) 之后。
//! 步骤见 `regalloc.rs`；这里是 riscv 的机器描述：
//!
//! - 预处理：`auipc` 在每个使用者前重算一份（结果放 `t3`），`%pcrel_lo` 配对的是紧挨着的那份；原来的删掉。
//! - 跨过调用（`call` / `jalr`）的只用被调用者保存的 `s*` / `fs*`；溢出值用前读进 `t0`–`t2` / `ft0`–`ft2`；
//!   没人用的整数结果直接写 `x0`。
//! - 保留不分配：`x0`、`ra`、`sp`、`gp`、`tp`、`t0`–`t3`、`t6`（临时、`auipc`、大偏移地址），有帧对象时的 `s0`；`ft0`–`ft2`。
//! - 带实参的 `bcond` 边拆块；参数经 `j` / `fallthrough` 传。帧指针 `s0`，返回地址 `ra`，返回是 `jr`。
//!
//! 偏移放不进 12 位时，用 `t6` 现算地址。

use alloc::string::String;
use alloc::vec;
use alloc::format;
use alloc::vec::Vec;

use mlircontext::{BlockId, IntoStatic, OpId, RegionId, Type, ValueId};
use mlirformat::dialects::riscv::{self, Fpr, Gpr, Hi20, Lo12};
use mlirformat::{At, Exec, SsaCfg};

use super::regalloc::{self, Cursor, Cx, Machine};
use crate::{Pass, PassCx, PassError};

/// riscv 的寄存器分配（线性扫描）与栈帧
#[derive(Default)]
pub struct RiscvRegAlloc;

impl RiscvRegAlloc {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for RiscvRegAlloc {
    fn name(&self) -> &str {
        "riscv-regalloc"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        regalloc::run::<Riscv>(ssa, cx.dialects(), op).map_err(|e| PassError::new(self.name(), e))
    }
}

/// 值放在哪类寄存器
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Class {
    X,
    F,
}

/// 值的寄存器：类与物理编号（`None` 为虚拟）
fn reg_of(t: &Type<'_>) -> Option<(Class, Option<u8>)> {
    if let Ok(g) = Gpr::try_from(t) {
        return Some((Class::X, g.num));
    }
    Fpr::try_from(t).ok().map(|f| (Class::F, f.num))
}

/// `op` 若是 `addi` 或访存，它的立即数 / 偏移（`%lo` 等符号的为 `None`）
fn imm_of(ssa: &SsaCfg<'_>, op: OpId) -> Option<i64> {
    let l = if let Some(a) = ssa.op_ref(op).get::<riscv::Addi>() {
        a.imm
    } else if let Some(a) = ssa.op_ref(op).get::<riscv::Lb>() {
        a.offset
    } else if let Some(a) = ssa.op_ref(op).get::<riscv::Lbu>() {
        a.offset
    } else if let Some(a) = ssa.op_ref(op).get::<riscv::Lh>() {
        a.offset
    } else if let Some(a) = ssa.op_ref(op).get::<riscv::Lhu>() {
        a.offset
    } else if let Some(a) = ssa.op_ref(op).get::<riscv::Lw>() {
        a.offset
    } else if let Some(a) = ssa.op_ref(op).get::<riscv::Lwu>() {
        a.offset
    } else if let Some(a) = ssa.op_ref(op).get::<riscv::Ld>() {
        a.offset
    } else if let Some(a) = ssa.op_ref(op).get::<riscv::Flw>() {
        a.offset
    } else if let Some(a) = ssa.op_ref(op).get::<riscv::Fld>() {
        a.offset
    } else if let Some(a) = ssa.op_ref(op).get::<riscv::Sb>() {
        a.offset
    } else if let Some(a) = ssa.op_ref(op).get::<riscv::Sh>() {
        a.offset
    } else if let Some(a) = ssa.op_ref(op).get::<riscv::Sw>() {
        a.offset
    } else if let Some(a) = ssa.op_ref(op).get::<riscv::Sd>() {
        a.offset
    } else if let Some(a) = ssa.op_ref(op).get::<riscv::Fsw>() {
        a.offset
    } else if let Some(a) = ssa.op_ref(op).get::<riscv::Fsd>() {
        a.offset
    } else {
        return None;
    };
    match l {
        Lo12::Imm(v) => Some(v),
        _ => None,
    }
}

/// 12 位有符号立即数放得下
const fn fits12(v: i64) -> bool {
    -2048 <= v && v < 2048
}

/// 大偏移现算地址用的寄存器（t6）
const ADDR: u8 = 31;
/// `auipc` 重算用的寄存器（t3）
const AUIPC: u8 = 28;

/// `t6 = v`（|v| < 2^31）
fn li(cx: &mut Cx<'_, '_>, c: &mut Cursor, v: i64) -> ValueId {
    let lo = (v << 52) >> 52;
    let hi = ((v - lo) >> 12) & 0xF_FFFF;
    let mut r = cx.val(c, &riscv::Lui { rd: Gpr::x(ADDR), imm: Hi20::Imm(hi) });
    if lo != 0 {
        r = cx.val(c, &riscv::Addiw { rs1: r, rd: Gpr::x(ADDR), imm: Lo12::Imm(lo) });
    }
    r
}

/// （基址, 12 位偏移）：放不进时用 t6 现算
fn addr(cx: &mut Cx<'_, '_>, c: &mut Cursor, base: ValueId, off: i64) -> (ValueId, i64) {
    if fits12(off) {
        return (base, off);
    }
    (Riscv::add_const(cx, c, base, off, ADDR), 0)
}

/// riscv 的机器描述
struct Riscv;

impl Machine for Riscv {
    type Class = Class;
    const GPR: Class = Class::X;
    const SP: u8 = 2;
    const FP: u8 = 8;
    const LR: u8 = 1;

    fn reg_of(t: &Type<'_>) -> Option<(Class, Option<u8>)> {
        reg_of(t)
    }

    fn assign(t: &Type<'_>, n: u8) -> Type<'static> {
        match reg_of(t) {
            Some((c, _)) => Self::phys(c, n),
            None => t.clone().into_static(),
        }
    }

    fn phys(class: Class, n: u8) -> Type<'static> {
        match class {
            Class::X => Gpr::x(n).into(),
            Class::F => Fpr::f(n).into(),
        }
    }

    /// ra、t*、a* / ft*、fa*
    fn caller_saved(c: Class, n: u8) -> bool {
        match c {
            Class::X => matches!(n, 1 | 5..=7 | 10..=17 | 28..=31),
            Class::F => matches!(n, 0..=7 | 10..=17 | 28..=31),
        }
    }

    fn pool(class: Class, with_fp: bool) -> (Vec<u8>, Vec<u8>) {
        match class {
            Class::X => {
                let caller = vec![10, 11, 12, 13, 14, 15, 16, 17, 29, 30];
                let mut callee = vec![9, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27];
                if with_fp {
                    callee.push(Self::FP);
                }
                (caller, callee)
            }
            Class::F => (vec![3, 4, 5, 6, 7, 10, 11, 12, 13, 14, 15, 16, 17, 28, 29, 30, 31], vec![8, 9, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27]),
        }
    }

    /// t0–t2，ft0–ft2
    fn scratch(class: Class) -> &'static [u8] {
        match class {
            Class::X => &[5, 6, 7],
            Class::F => &[0, 1, 2],
        }
    }

    fn sink(class: Class) -> Option<u8> {
        (class == Class::X).then_some(0)
    }

    /// `x0`；没有调用时 `ra` 不会被覆盖（也不参与分配）
    fn keep_physical(class: Class, n: u8, has_calls: bool) -> bool {
        class == Class::X && (n == 0 || (n == 1 && !has_calls))
    }

    /// `addi rd, rs, 0` / `fsgnj.d rd, rs, rs`
    fn copy_src(ssa: &SsaCfg<'_>, op: OpId) -> Option<ValueId> {
        if let Some(a) = ssa.op_ref(op).get::<riscv::Addi>() {
            return matches!(a.imm, Lo12::Imm(0)).then_some(a.rs1);
        }
        let a = ssa.op_ref(op).get::<riscv::FsgnjD>()?;
        (a.rs1 == a.rs2).then_some(a.rs1)
    }

    fn is_call(ssa: &SsaCfg<'_>, op: OpId) -> bool {
        matches!(ssa.op_ref(op).name(), "riscv.call" | "riscv.jalr")
    }

    fn is_ret(ssa: &SsaCfg<'_>, op: OpId) -> bool {
        ssa.op_ref(op).name() == "riscv.jr"
    }

    fn jump(ssa: &SsaCfg<'_>, op: OpId) -> Option<(BlockId, Vec<ValueId>)> {
        match ssa.op_ref(op).name() {
            "riscv.j" => ssa.op_ref(op).get::<riscv::J>().map(|j| (j.dest, j.dest_args)),
            "riscv.fallthrough" => ssa.op_ref(op).get::<riscv::Fallthrough>().map(|j| (j.dest, j.dest_args)),
            _ => None,
        }
    }

    fn set_jump_args(ssa: &mut SsaCfg<'_>, op: OpId, args: Vec<ValueId>) -> Result<(), String> {
        let r = match ssa.op_ref(op).name() {
            "riscv.j" => {
                let j = ssa.op_ref(op).get::<riscv::J>().ok_or("不是 j")?;
                ssa.op_mut(op).update(&riscv::J { dest: j.dest, dest_args: args })
            }
            _ => {
                let j = ssa.op_ref(op).get::<riscv::Fallthrough>().ok_or("不是 fallthrough")?;
                ssa.op_mut(op).update(&riscv::Fallthrough { dest: j.dest, dest_args: args })
            }
        };
        r.map_err(|e| format!("{e:?}"))
    }

    /// `add sp, k`（`k` 是常量），或 `addi` / 访存的立即数 / 偏移
    fn sp_offset(ssa: &SsaCfg<'_>, op: OpId, sp: ValueId) -> Option<i64> {
        if let Some(a) = ssa.op_ref(op).get::<riscv::Add>() {
            let k = if a.rs1 == sp { a.rs2 } else { a.rs1 };
            return const_of(ssa, k);
        }
        imm_of(ssa, op)
    }

    /// `auipc` 在每个使用者前重算
    fn prepare(cx: &mut Cx<'_, '_>, region: RegionId) {
        let ops: Vec<OpId> = cx.ssa.region_ref(region).blocks().iter().flat_map(|&b| cx.ssa.block(b).ops()).filter(|&o| cx.ssa.op_ref(o).name() == "riscv.auipc").collect();
        for a in ops {
            let Some(op) = cx.ssa.op_ref(a).get::<riscv::Auipc>() else { continue };
            let v = cx.ssa.op_ref(a).result(0);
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

    /// 带实参的 `bcond` 边拆出一个块，实参改由新块的 `j` / `fallthrough` 传
    fn split_arg_edges(cx: &mut Cx<'_, '_>, region: RegionId) -> Result<(), String> {
        for b in cx.ssa.region_ref(region).blocks().to_vec() {
            let Some(t) = cx.ssa.block(b).ops().last() else { continue };
            match cx.ssa.op_ref(t).name() {
                "riscv.j" | "riscv.fallthrough" => {}
                "riscv.bcond" => {
                    let Some(mut br) = cx.ssa.op_ref(t).get::<riscv::Bcond>() else { continue };
                    if br.dest_args.is_empty() && br.fall_args.is_empty() {
                        continue;
                    }
                    if !br.dest_args.is_empty() {
                        let e = cx.ssa.region_mut(region).add_block();
                        let mut c = Cursor { at: At::End(e) };
                        cx.put(&mut c, &riscv::J { dest: br.dest, dest_args: core::mem::take(&mut br.dest_args) });
                        br.dest = e;
                    }
                    if !br.fall_args.is_empty() {
                        // 落空的后继须紧跟在后：新块插在本块之后，再落空到原来的后继
                        let at = cx.ssa.region_ref(region).blocks().iter().position(|&x| x == b).expect("本 region 的块");
                        let e = cx.ssa.region_mut(region).insert_block(at + 1);
                        let mut c = Cursor { at: At::End(e) };
                        cx.put(&mut c, &riscv::Fallthrough { dest: br.fall, dest_args: core::mem::take(&mut br.fall_args) });
                        br.fall = e;
                    }
                    cx.ssa.op_mut(t).update(&br).map_err(|e| format!("{e:?}"))?;
                }
                name => {
                    if cx.ssa.op_ref(t).successors().iter().any(|&s| !cx.ssa.block(s).args().is_empty()) {
                        return Err(format!("`{name}` 给后继传参，还不支持"));
                    }
                }
            }
        }
        Ok(())
    }

    fn mv(cx: &mut Cx<'_, '_>, c: &mut Cursor, src: ValueId, dst: u8) -> ValueId {
        match reg_of(cx.ssa.value(src).ty()) {
            Some((Class::F, _)) => cx.val(c, &riscv::FsgnjD { rs1: src, rs2: src, rd: Fpr::f(dst) }),
            _ => cx.val(c, &riscv::Addi { rs1: src, rd: Gpr::x(dst), imm: Lo12::Imm(0) }),
        }
    }

    fn copy_virt(cx: &mut Cx<'_, '_>, c: &mut Cursor, src: ValueId) -> ValueId {
        match reg_of(cx.ssa.value(src).ty()) {
            Some((Class::F, _)) => cx.val(c, &riscv::FsgnjD { rs1: src, rs2: src, rd: Fpr::default() }),
            _ => cx.val(c, &riscv::Addi { rs1: src, rd: Gpr::default(), imm: Lo12::Imm(0) }),
        }
    }

    fn load(cx: &mut Cx<'_, '_>, c: &mut Cursor, ty: &Type<'_>, base: ValueId, off: i64, rd: Option<u8>) -> ValueId {
        let (base, off) = addr(cx, c, base, off);
        match reg_of(ty) {
            Some((Class::F, _)) => cx.val(c, &riscv::Fld { rs1: base, rd: Fpr { num: rd }, offset: Lo12::Imm(off) }),
            _ => cx.val(c, &riscv::Ld { rs1: base, rd: Gpr { num: rd }, offset: Lo12::Imm(off) }),
        }
    }

    fn store(cx: &mut Cx<'_, '_>, c: &mut Cursor, v: ValueId, base: ValueId, off: i64) {
        let (base, off) = addr(cx, c, base, off);
        match reg_of(cx.ssa.value(v).ty()) {
            Some((Class::F, _)) => cx.put(c, &riscv::Fsd { data: v, rs1: base, offset: Lo12::Imm(off) }),
            _ => cx.put(c, &riscv::Sd { data: v, rs1: base, offset: Lo12::Imm(off) }),
        };
    }

    fn add_const(cx: &mut Cx<'_, '_>, c: &mut Cursor, base: ValueId, v: i64, rd: u8) -> ValueId {
        if fits12(v) {
            cx.val(c, &riscv::Addi { rs1: base, rd: Gpr::x(rd), imm: Lo12::Imm(v) })
        } else {
            let k = li(cx, c, v);
            cx.val(c, &riscv::Add { rs1: base, rs2: k, rd: Gpr::x(rd) })
        }
    }
}

/// `v` 若是由 `x0` 起算的常量（`addi` / `addiw` / `lui` / `slli` 链），它的值
fn const_of(ssa: &SsaCfg<'_>, v: ValueId) -> Option<i64> {
    let Some(o) = ssa.value(v).defining_op() else {
        return (reg_of(ssa.value(v).ty()) == Some((Class::X, Some(0)))).then_some(0);
    };
    let imm = |l: &Lo12| match l {
        Lo12::Imm(v) => Some(*v),
        _ => None,
    };
    if let Some(a) = ssa.op_ref(o).get::<riscv::Addi>() {
        return Some(const_of(ssa, a.rs1)? + imm(&a.imm)?);
    }
    if let Some(a) = ssa.op_ref(o).get::<riscv::Addiw>() {
        return Some(i64::from((const_of(ssa, a.rs1)? + imm(&a.imm)?) as i32));
    }
    if let Some(a) = ssa.op_ref(o).get::<riscv::Lui>() {
        let Hi20::Imm(h) = a.imm else { return None };
        return Some(i64::from((h << 12) as i32));
    }
    if let Some(a) = ssa.op_ref(o).get::<riscv::Slli>() {
        return Some(const_of(ssa, a.rs1)? << a.shamt);
    }
    None
}

