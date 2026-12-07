//! `RiscvRegAlloc`：riscv 方言（RV64，LP64D）的寄存器分配与栈帧，跑在 [`LlvmToRiscv`](crate::LlvmToRiscv) 之后。
//!
//! 第一版是"全部溢出"：每个虚拟寄存器值（`!riscv.x` / `!riscv.f`）在栈上有一个 8 字节的槽，定义后马上存回，
//! 每次使用前从槽里读到临时寄存器。慢，但对任意控制流都对，作为以后真正分配的基线。
//!
//! 对每个有函数体的 `func.func`：
//! 1. `auipc` 在每个使用者前重算一份（结果放 `t3`），`%pcrel_lo` 配对的是紧挨着的那份；原来的删掉。
//! 2. 物理寄存器的值若跨块使用、或定义与使用之间被覆盖（同一寄存器再被定义，或经过调用而寄存器是调用者保存的），
//!    定义后马上拷进一个虚拟寄存器。`x0` 与进入时的 `sp` 除外。
//! 3. 非入口块的块参数：每个参数一个"传入槽"，前驱的分支把实参存进传入槽（带实参的 `bcond` 边先拆出一个块），
//!    块开头从传入槽读出一个新值代替参数（再按普通值溢出）。这样各实参的写入是并行的。
//! 4. 逐个 op：虚拟操作数从槽读进 `t0`–`t2` / `ft0`–`ft2`，虚拟结果换成 `t0`、`t1` / `ft0`、`ft1`，op 后存回槽。
//! 5. 栈帧（`N` 为 16 的倍数，`sp1 = sp_in - N`）：`[sp1, sp1 + S)` 是溢出槽，`sp1 + S` 存调用方的 `s0`，
//!    `[sp_in - A, sp_in)` 是选指令放好的帧对象（`sp_in - 偏移`，见 `LlvmToRiscv`）。函数里用到 `sp_in` 的地方
//!    换成帧指针 `s0 = sp_in`；返回（`jr`）前恢复 `s0` 与 `sp`。没有帧对象就不用 `s0`。
//!
//! 偏移放不进 12 位时，用 `t6` 现算地址。

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::vec::Vec;

use mlircontext::{BlockId, FunctionType, IntoStatic, Op, OpId, RegionId, Type, ValueId};
use mlirformat::dialects::func;
use mlirformat::dialects::riscv::{self, Fpr, Gpr, Hi20, Lo12};
use mlirformat::{At, Dialects, Exec, SsaCfg};

use crate::{Pass, PassCx, PassError};

/// riscv 的寄存器分配与栈帧（全部溢出）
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
        let funcs: Vec<OpId> = ssa.preorder(op).filter(|&o| ssa.name(o) == "func.func").collect();
        for f in funcs {
            let r = ssa.region(f, 0);
            if ssa.blocks(r).is_empty() {
                continue;
            }
            Func::new(ssa, cx.dialects(), r).run().map_err(|e| PassError::new(self.name(), e))?;
            // 入口块添了 live-in 参数（sp、s0）：签名跟着入口块参数走
            let entry = ssa.blocks(r)[0];
            let inputs: Vec<Type<'static>> = ssa.args(entry).iter().map(|&a| ssa.value_type(a).clone().into_static()).collect();
            if let Some(mut func) = ssa.get::<func::FuncOp>(f) {
                func.function_type = Type::Function(Box::new(FunctionType { inputs, results: Vec::new() }));
                ssa.update(f, &func).map_err(|e| PassError::new(self.name(), format!("{e:?}")))?;
            }
        }
        Ok(())
    }
}

/// 值放在哪类寄存器
#[derive(Clone, Copy, PartialEq, Eq)]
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

/// 调用会覆盖的（调用者保存的）寄存器：ra、t*、a* / ft*、fa*
fn caller_saved(c: Class, n: u8) -> bool {
    match c {
        Class::X => matches!(n, 1 | 5..=7 | 10..=17 | 28..=31),
        Class::F => matches!(n, 0..=7 | 10..=17 | 28..=31),
    }
}

/// `op` 若是 `addi` 或访存，它的立即数 / 偏移（`%lo` 等符号的为 `None`）
fn imm_of(ssa: &SsaCfg<'_>, op: OpId) -> Option<i64> {
    let l = if let Some(a) = ssa.get::<riscv::Addi>(op) {
        a.imm
    } else if let Some(a) = ssa.get::<riscv::Lb>(op) {
        a.offset
    } else if let Some(a) = ssa.get::<riscv::Lbu>(op) {
        a.offset
    } else if let Some(a) = ssa.get::<riscv::Lh>(op) {
        a.offset
    } else if let Some(a) = ssa.get::<riscv::Lhu>(op) {
        a.offset
    } else if let Some(a) = ssa.get::<riscv::Lw>(op) {
        a.offset
    } else if let Some(a) = ssa.get::<riscv::Lwu>(op) {
        a.offset
    } else if let Some(a) = ssa.get::<riscv::Ld>(op) {
        a.offset
    } else if let Some(a) = ssa.get::<riscv::Flw>(op) {
        a.offset
    } else if let Some(a) = ssa.get::<riscv::Fld>(op) {
        a.offset
    } else if let Some(a) = ssa.get::<riscv::Sb>(op) {
        a.offset
    } else if let Some(a) = ssa.get::<riscv::Sh>(op) {
        a.offset
    } else if let Some(a) = ssa.get::<riscv::Sw>(op) {
        a.offset
    } else if let Some(a) = ssa.get::<riscv::Sd>(op) {
        a.offset
    } else if let Some(a) = ssa.get::<riscv::Fsw>(op) {
        a.offset
    } else if let Some(a) = ssa.get::<riscv::Fsd>(op) {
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

const SP: u8 = 2;
const FP: u8 = 8;
/// `auipc` 重算用的寄存器（t3）
const AUIPC: u8 = 28;
/// 大偏移现算地址用的寄存器（t6）
const ADDR: u8 = 31;
/// 操作数 / 结果用的临时寄存器：t0–t2，ft0–ft2
const XTMP: [u8; 3] = [5, 6, 7];
const FTMP: [u8; 3] = [0, 1, 2];

/// 往 `at` 处依次插 op：`Before` 一直插在那个 op 前，其余插在上一个插入的 op 后
struct Cursor {
    at: At,
}

/// 一个函数的分配
struct Func<'s, 'a> {
    ssa: &'s mut SsaCfg<'a>,
    dialects: &'s Dialects,
    region: RegionId,
    /// 溢出后 `sp` 的值（先用占位值，帧大小定了再建）
    sp1: ValueId,
    /// 虚拟值 → 槽（相对 `sp1` 的偏移）
    slots: BTreeMap<ValueId, i64>,
    /// 槽区已用的字节数
    used: i64,
}

impl<'s, 'a> Func<'s, 'a> {
    fn new(ssa: &'s mut SsaCfg<'a>, dialects: &'s Dialects, region: RegionId) -> Self {
        let sp1 = ssa.forward(Gpr::x(SP).into());
        Self { ssa, dialects, region, sp1, slots: BTreeMap::new(), used: 0 }
    }

    fn run(mut self) -> Result<(), alloc::string::String> {
        let entry = self.ssa.blocks(self.region)[0];
        let sp_in = self.live_in(entry, SP);
        self.rematerialize_auipc();
        self.localize_physical(entry, sp_in);
        let frame = self.frame_extent(sp_in)?;
        // 帧对象经帧指针访问（先用占位值，序言里定义）
        let fp = (frame > 0).then(|| {
            let fp = self.ssa.forward(Gpr::x(FP).into());
            self.ssa.replace_all_uses(sp_in, fp);
            fp
        });
        self.block_args()?;
        self.spill_everything()?;

        // 帧：溢出槽 + 调用方的 s0 + 帧对象
        let save = self.used;
        let n = (save + 8 + frame + 15) / 16 * 16;
        let mut c = Cursor { at: At::Start(entry) };
        let sp1 = if fits12(-n) {
            self.put(&mut c, &riscv::Addi { rs1: sp_in, rd: Gpr::x(SP), imm: Lo12::Imm(-n) })
        } else {
            let k = self.li(&mut c, n);
            self.put(&mut c, &riscv::Sub { rs1: sp_in, rs2: k, rd: Gpr::x(SP) })
        };
        let sp1 = self.ssa.result(sp1, 0);
        self.ssa.define(self.sp1, sp1);
        self.sp1 = sp1;
        if let Some(fp) = fp {
            let s0_in = self.live_in(entry, FP);
            let (base, off) = self.addr(&mut c, save);
            self.put(&mut c, &riscv::Sd { data: s0_in, rs1: base, offset: Lo12::Imm(off) });
            let new = self.offset(&mut c, sp1, n, FP);
            self.ssa.define(fp, new);
        }
        // 返回前恢复 s0、sp
        let rets: Vec<OpId> = self.ops().into_iter().filter(|&o| self.ssa.name(o) == "riscv.jr").collect();
        for r in rets {
            let mut c = Cursor { at: At::Before(r) };
            if fp.is_some() {
                let (base, off) = self.addr(&mut c, save);
                self.put(&mut c, &riscv::Ld { rs1: base, rd: Gpr::x(FP), offset: Lo12::Imm(off) });
            }
            self.offset(&mut c, sp1, n, SP);
        }
        Ok(())
    }

    /// 函数里的 op，按块的次序
    fn ops(&self) -> Vec<OpId> {
        self.ssa.blocks(self.region).iter().flat_map(|&b| self.ssa.block_ops(b)).collect()
    }

    /// 在 `c` 处插 op `t`
    fn put<T: Op<'a>>(&mut self, c: &mut Cursor, t: &T) -> OpId {
        let name = format!("{}.{}", T::DIALECT, T::NAME);
        let mut st = t.state();
        st.kind = self.dialects.kind_of(&name);
        let op = self.ssa.create(name, st);
        self.ssa.insert(op, c.at);
        match c.at {
            At::Before(_) | At::End(_) => {}
            At::Start(_) | At::After(_) => c.at = At::After(op),
        }
        op
    }

    /// 入口块里物理寄存器 `n` 的 live-in（没有就添一个入口块参数）
    fn live_in(&mut self, entry: BlockId, n: u8) -> ValueId {
        let ty: Type<'static> = Gpr::x(n).into();
        if let Some(&v) = self.ssa.args(entry).iter().find(|&&v| reg_of(self.ssa.value_type(v)) == Some((Class::X, Some(n)))) {
            return v;
        }
        self.ssa.add_arg(entry, ty, None)
    }

    /// `t6 = v`（|v| < 2^31）
    fn li(&mut self, c: &mut Cursor, v: i64) -> ValueId {
        let lo = (v << 52) >> 52;
        let hi = ((v - lo) >> 12) & 0xF_FFFF;
        let o = self.put(c, &riscv::Lui { rd: Gpr::x(ADDR), imm: Hi20::Imm(hi) });
        let mut r = self.ssa.result(o, 0);
        if lo != 0 {
            let o = self.put(c, &riscv::Addiw { rs1: r, rd: Gpr::x(ADDR), imm: Lo12::Imm(lo) });
            r = self.ssa.result(o, 0);
        }
        r
    }

    /// 物理寄存器 `rd = base + v`
    fn offset(&mut self, c: &mut Cursor, base: ValueId, v: i64, rd: u8) -> ValueId {
        let o = if fits12(v) {
            self.put(c, &riscv::Addi { rs1: base, rd: Gpr::x(rd), imm: Lo12::Imm(v) })
        } else {
            let k = self.li(c, v);
            self.put(c, &riscv::Add { rs1: base, rs2: k, rd: Gpr::x(rd) })
        };
        self.ssa.result(o, 0)
    }

    /// 槽区偏移 `off` 的地址：（基址, 12 位偏移）
    fn addr(&mut self, c: &mut Cursor, off: i64) -> (ValueId, i64) {
        if fits12(off) {
            return (self.sp1, off);
        }
        let a = self.offset(c, self.sp1, off, ADDR);
        (a, 0)
    }

    /// 新的 8 字节槽
    fn new_slot(&mut self) -> i64 {
        let s = self.used;
        self.used += 8;
        s
    }

    /// 从槽 `off` 读出类为 `class` 的值到寄存器 `rd`（物理编号；`None` 为虚拟）
    fn load(&mut self, c: &mut Cursor, class: Class, off: i64, rd: Option<u8>) -> ValueId {
        let (base, off) = self.addr(c, off);
        let o = match class {
            Class::X => self.put(c, &riscv::Ld { rs1: base, rd: Gpr { num: rd }, offset: Lo12::Imm(off) }),
            Class::F => self.put(c, &riscv::Fld { rs1: base, rd: Fpr { num: rd }, offset: Lo12::Imm(off) }),
        };
        self.ssa.result(o, 0)
    }

    /// 把 `v` 存进槽 `off`
    fn store(&mut self, c: &mut Cursor, v: ValueId, off: i64) -> Result<(), alloc::string::String> {
        let Some((class, _)) = reg_of(self.ssa.value_type(v)) else {
            return Err(format!("值的类型 `{}` 不是寄存器", self.ssa.value_type(v)));
        };
        let (base, off) = self.addr(c, off);
        match class {
            Class::X => self.put(c, &riscv::Sd { data: v, rs1: base, offset: Lo12::Imm(off) }),
            Class::F => self.put(c, &riscv::Fsd { data: v, rs1: base, offset: Lo12::Imm(off) }),
        };
        Ok(())
    }

    /// 第 1 步：`auipc` 在每个使用者前重算
    fn rematerialize_auipc(&mut self) {
        let auipcs: Vec<OpId> = self.ops().into_iter().filter(|&o| self.ssa.name(o) == "riscv.auipc").collect();
        for a in auipcs {
            let Some(op) = self.ssa.get::<riscv::Auipc>(a) else { continue };
            let v = self.ssa.result(a, 0);
            let mut users: Vec<OpId> = self.ssa.uses(v).iter().map(|u| u.op).collect();
            users.dedup();
            for u in users {
                let mut c = Cursor { at: At::Before(u) };
                let n = self.put(&mut c, &riscv::Auipc { rd: Gpr::x(AUIPC), imm: op.imm.clone() });
                let nv = self.ssa.result(n, 0);
                self.ssa.replace_uses_if(v, nv, |x| x.op == u);
            }
            self.ssa.erase(a);
        }
    }

    /// 第 2 步：活得不够"局部"的物理寄存器值拷进虚拟寄存器
    fn localize_physical(&mut self, entry: BlockId, sp_in: ValueId) {
        let mut defs: Vec<(ValueId, BlockId, Option<OpId>)> = Vec::new();
        for &a in self.ssa.args(entry) {
            defs.push((a, entry, None));
        }
        for b in self.ssa.blocks(self.region).to_vec() {
            for o in self.ssa.block_ops(b) {
                for &r in self.ssa.results(o) {
                    defs.push((r, b, Some(o)));
                }
            }
        }
        for (v, b, def) in defs {
            let Some((class, Some(n))) = reg_of(self.ssa.value_type(v)) else { continue };
            if v == sp_in || (class == Class::X && n == 0) || !self.ssa.has_uses(v) || self.is_local(v, b, def, class, n) {
                continue;
            }
            let mut c = Cursor { at: def.map_or(At::Start(b), At::After) };
            let copy = match class {
                Class::X => self.put(&mut c, &riscv::Addi { rs1: v, rd: Gpr::default(), imm: Lo12::Imm(0) }),
                Class::F => self.put(&mut c, &riscv::FsgnjD { rs1: v, rs2: v, rd: Fpr::default() }),
            };
            let nv = self.ssa.result(copy, 0);
            self.ssa.replace_uses_if(v, nv, |u| u.op != copy);
        }
    }

    /// 物理寄存器 `class`/`n` 的值 `v`（在块 `b` 里由 `def` 定义，`None` 为块参数）的使用都在 `b` 里、且其间没被覆盖
    fn is_local(&self, v: ValueId, b: BlockId, def: Option<OpId>, class: Class, n: u8) -> bool {
        let users: Vec<OpId> = self.ssa.uses(v).iter().map(|u| u.op).collect();
        if users.iter().any(|&u| self.ssa.parent_block(u) != Some(b)) {
            return false;
        }
        let mut cur = match def {
            Some(d) => self.ssa.next_op(d),
            None => self.ssa.first_op(b),
        };
        let mut left = users.len();
        while let Some(o) = cur {
            left -= users.iter().filter(|&&u| u == o).count();
            if left == 0 {
                return true;
            }
            let name = self.ssa.name(o);
            if matches!(name, "riscv.call" | "riscv.jalr") && caller_saved(class, n) {
                return false;
            }
            if self.ssa.results(o).iter().any(|&r| reg_of(self.ssa.value_type(r)) == Some((class, Some(n)))) {
                return false;
            }
            cur = self.ssa.next_op(o);
        }
        false
    }

    /// 帧对象占的字节数：`sp_in` 的使用者里最深的负偏移（`add` 的常量，或 `addi` / 访存的立即数 / 偏移）
    fn frame_extent(&self, sp_in: ValueId) -> Result<i64, alloc::string::String> {
        let mut deepest = 0i64;
        for u in self.ssa.uses(sp_in) {
            let off = if let Some(a) = self.ssa.get::<riscv::Add>(u.op) {
                let k = if a.rs1 == sp_in { a.rs2 } else { a.rs1 };
                self.const_of(k).ok_or("`sp` 加的不是常量")?
            } else {
                imm_of(self.ssa, u.op).ok_or_else(|| format!("`{}` 用到 `sp` 的方式不认识", self.ssa.name(u.op)))?
            };
            deepest = deepest.min(off);
        }
        Ok(-deepest)
    }

    /// `v` 若是由 `x0` 起算的常量（`addi` / `addiw` / `lui` / `slli` 链），它的值
    fn const_of(&self, v: ValueId) -> Option<i64> {
        let Some(o) = self.ssa.defining_op(v) else {
            return (reg_of(self.ssa.value_type(v)) == Some((Class::X, Some(0)))).then_some(0);
        };
        let imm = |l: &Lo12| match l {
            Lo12::Imm(v) => Some(*v),
            _ => None,
        };
        if let Some(a) = self.ssa.get::<riscv::Addi>(o) {
            return Some(self.const_of(a.rs1)? + imm(&a.imm)?);
        }
        if let Some(a) = self.ssa.get::<riscv::Addiw>(o) {
            return Some(i64::from((self.const_of(a.rs1)? + imm(&a.imm)?) as i32));
        }
        if let Some(a) = self.ssa.get::<riscv::Lui>(o) {
            let Hi20::Imm(h) = a.imm else { return None };
            return Some(i64::from((h << 12) as i32));
        }
        if let Some(a) = self.ssa.get::<riscv::Slli>(o) {
            return Some(self.const_of(a.rs1)? << a.shamt);
        }
        None
    }

    /// 第 3 步：非入口块的块参数经传入槽传递
    fn block_args(&mut self) -> Result<(), alloc::string::String> {
        let blocks = self.ssa.blocks(self.region).to_vec();
        let mut incoming: BTreeMap<BlockId, Vec<i64>> = BTreeMap::new();
        for &b in &blocks[1..] {
            let n = self.ssa.args(b).len();
            if n > 0 {
                let s = (0..n).map(|_| self.new_slot()).collect();
                incoming.insert(b, s);
            }
        }
        if incoming.is_empty() {
            return Ok(());
        }
        // 前驱：实参存进传入槽
        for &b in &blocks {
            let Some(t) = self.ssa.block_ops(b).last() else { continue };
            match self.ssa.name(t) {
                "riscv.j" => {
                    let Some(mut j) = self.ssa.get::<riscv::J>(t) else { continue };
                    self.pass_args(At::Before(t), j.dest, &j.dest_args, &incoming)?;
                    j.dest_args.clear();
                    self.ssa.update(t, &j).map_err(|e| format!("{e:?}"))?;
                }
                "riscv.fallthrough" => {
                    let Some(mut j) = self.ssa.get::<riscv::Fallthrough>(t) else { continue };
                    self.pass_args(At::Before(t), j.dest, &j.dest_args, &incoming)?;
                    j.dest_args.clear();
                    self.ssa.update(t, &j).map_err(|e| format!("{e:?}"))?;
                }
                "riscv.bcond" => {
                    let Some(mut br) = self.ssa.get::<riscv::Bcond>(t) else { continue };
                    if !br.dest_args.is_empty() {
                        let e = self.ssa.add_block(self.region);
                        self.pass_args(At::End(e), br.dest, &br.dest_args, &incoming)?;
                        let mut c = Cursor { at: At::End(e) };
                        self.put(&mut c, &riscv::J { dest: br.dest, dest_args: Vec::new() });
                        br.dest = e;
                        br.dest_args.clear();
                    }
                    if !br.fall_args.is_empty() {
                        // 落空的后继须紧跟在后：新块插在本块之后，再落空到原来的后继
                        let at = self.ssa.blocks(self.region).iter().position(|&x| x == b).expect("本 region 的块");
                        let e = self.ssa.insert_block(self.region, at + 1);
                        self.pass_args(At::End(e), br.fall, &br.fall_args, &incoming)?;
                        let mut c = Cursor { at: At::End(e) };
                        self.put(&mut c, &riscv::Fallthrough { dest: br.fall, dest_args: Vec::new() });
                        br.fall = e;
                        br.fall_args.clear();
                    }
                    self.ssa.update(t, &br).map_err(|e| format!("{e:?}"))?;
                }
                _ => {
                    if !self.ssa.successors(t).is_empty() && self.ssa.successors(t).iter().any(|s| incoming.contains_key(s)) {
                        return Err(format!("`{}` 给后继传参，还不支持", self.ssa.name(t)));
                    }
                }
            }
        }
        // 块开头从传入槽读出参数
        for (b, slots) in incoming {
            let mut c = Cursor { at: At::Start(b) };
            let args = self.ssa.args(b).to_vec();
            for (&a, &s) in args.iter().zip(&slots) {
                let Some((class, _)) = reg_of(self.ssa.value_type(a)) else {
                    return Err(format!("块参数的类型 `{}` 不是寄存器", self.ssa.value_type(a)));
                };
                let v = self.load(&mut c, class, s, None);
                self.ssa.replace_all_uses(a, v);
            }
            for i in (0..args.len()).rev() {
                self.ssa.erase_arg(b, i);
            }
        }
        Ok(())
    }

    /// 在 `at` 处把 `args` 存进 `dest` 的传入槽
    fn pass_args(&mut self, at: At, dest: BlockId, args: &[ValueId], incoming: &BTreeMap<BlockId, Vec<i64>>) -> Result<(), alloc::string::String> {
        if args.is_empty() {
            return Ok(());
        }
        let slots = incoming.get(&dest).ok_or("后继没有块参数却收到实参")?.clone();
        let mut c = Cursor { at };
        for (&v, s) in args.iter().zip(slots) {
            self.store(&mut c, v, s)?;
        }
        Ok(())
    }

    /// 第 4 步：每个虚拟值一个槽；用前读、定义后存
    fn spill_everything(&mut self) -> Result<(), alloc::string::String> {
        let ops = self.ops();
        for &o in &ops {
            for r in self.ssa.results(o).to_vec() {
                if let Some((_, None)) = reg_of(self.ssa.value_type(r)) {
                    let s = self.new_slot();
                    self.slots.insert(r, s);
                }
            }
        }
        for o in ops {
            // 操作数：同一个值只读一次
            let mut got: Vec<(ValueId, ValueId)> = Vec::new();
            let (mut xi, mut fi) = (0usize, 0usize);
            let operands = self.ssa.operands(o).to_vec();
            let mut c = Cursor { at: At::Before(o) };
            for (i, v) in operands.into_iter().enumerate() {
                let Some(&s) = self.slots.get(&v) else {
                    if let Some((_, None)) = reg_of(self.ssa.value_type(v)) {
                        return Err(format!("`{}` 用到的虚拟寄存器值没有定义", self.ssa.name(o)));
                    }
                    continue;
                };
                let nv = match got.iter().find(|(old, _)| *old == v) {
                    Some(&(_, nv)) => nv,
                    None => {
                        let (class, _) = reg_of(self.ssa.value_type(v)).expect("有槽的是寄存器值");
                        let rd = match class {
                            Class::X => XTMP.get(xi).copied(),
                            Class::F => FTMP.get(fi).copied(),
                        };
                        let Some(rd) = rd else {
                            return Err(format!("`{}` 的虚拟寄存器操作数超过 3 个", self.ssa.name(o)));
                        };
                        match class {
                            Class::X => xi += 1,
                            Class::F => fi += 1,
                        }
                        let nv = self.load(&mut c, class, s, Some(rd));
                        got.push((v, nv));
                        nv
                    }
                };
                self.ssa.set_operand(o, i, nv);
            }
            // 结果：换成临时寄存器，op 后存回
            let (mut xi, mut fi) = (0usize, 0usize);
            let mut c = Cursor { at: At::After(o) };
            for r in self.ssa.results(o).to_vec() {
                let Some(&s) = self.slots.get(&r) else { continue };
                let (class, _) = reg_of(self.ssa.value_type(r)).expect("有槽的是寄存器值");
                let ty: Type<'static> = match class {
                    Class::X => Gpr::x(*XTMP.get(xi).ok_or("虚拟结果太多")?).into(),
                    Class::F => Fpr::f(*FTMP.get(fi).ok_or("虚拟结果太多")?).into(),
                };
                match class {
                    Class::X => xi += 1,
                    Class::F => fi += 1,
                }
                self.ssa.set_value_type(r, ty);
                self.store(&mut c, r, s)?;
            }
        }
        Ok(())
    }
}
