//! `RiscvRegAlloc`：riscv 方言（RV64，LP64D）的寄存器分配与栈帧，跑在 [`LlvmToRiscv`](crate::LlvmToRiscv) 之后。
//!
//! 对每个有函数体的 `func.func`：
//! 1. `auipc` 在每个使用者前重算一份（结果放 `t3`），`%pcrel_lo` 配对的是紧挨着的那份；原来的删掉。
//! 2. 物理寄存器的值若跨块使用、或定义与使用之间被覆盖（同一寄存器再被定义，或经过调用而寄存器是调用者保存的），
//!    定义后马上拷进一个虚拟寄存器。`x0`、进入时的 `sp`、没有调用的函数里的 `ra` 除外。之后物理寄存器的值都是块内的短区间。
//! 3. 带实参的 `bcond` 边拆出一个块（`j` / 落空），块参数只经 `j` / `fallthrough` 传。
//! 4. 线性扫描：按块的次序给 op 编号（使用在 `2i`，定义在 `2i+1`），迭代求各块入口 / 出口活跃的虚拟值，
//!    每个虚拟值的区间取外包（定义、使用、活跃的块边界）。区间按起点排序依次分配：
//!    - 与物理寄存器值的区间（实参、返回值、调用的隐式定义等）重叠的寄存器不能用；
//!    - 跨过调用（`call` / `jalr`）的只用被调用者保存的 `s*` / `fs*`，否则先用调用者保存的；
//!    - 没有空闲寄存器时，溢出活跃区间里终点最远的（比当前的远才换），溢出的值整个生命期在栈槽里：
//!      用前读进 `t0`–`t2` / `ft0`–`ft2`，定义后从 `t0`、`t1` / `ft0`、`ft1` 存回；
//!    - 没人用的整数结果直接写 `x0`。
//!    保留不分配：`x0`、`ra`、`sp`、`gp`、`tp`、`t0`–`t3`、`t6`（临时、`auipc`、大偏移地址），有帧对象时的 `s0`；`ft0`–`ft2`。
//! 5. 分支传参：在 `j` / `fallthrough` 前做并行拷贝（先存进溢出的形参，再寄存器间移动、成环时借 `t0` / `ft0`，
//!    最后从栈槽读进寄存器），实参换成落在形参寄存器里的值；溢出的形参删掉。
//! 6. 栈帧（`N` 为 16 的倍数，`sp1 = sp_in - N`）：`[sp1, sp1 + O)` 是调用时栈上实参区（选指令用 `addi sp, sp, 0`
//!    标出"调用时的 sp"），`[sp1 + O, sp1 + S)` 是溢出槽，之后存用到的被调用者保存寄存器与
//!    调用方的 `s0`，`[sp_in - A, sp_in)` 是选指令放好的帧对象（`sp_in - 偏移`，见 `LlvmToRiscv`）。函数里用到
//!    `sp_in` 的地方（帧对象、栈上传进来的实参）换成帧指针 `s0 = sp_in`；返回（`jr`）前把返回地址拷进 `ra`，恢复被调用者保存寄存器、`s0` 与 `sp`。
//!    没用到 `sp_in` 就不用 `s0` 作帧指针。
//!
//! 偏移放不进 12 位时，用 `t6` 现算地址。

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec;
use alloc::format;
use alloc::vec::Vec;

use mlircontext::{BlockId, FunctionType, IntoStatic, Op, OpId, RegionId, Type, ValueId};
use mlirformat::dialects::func;
use mlirformat::dialects::riscv::{self, Fpr, Gpr, Hi20, Lo12};
use mlirformat::{At, Dialects, Exec, SsaCfg};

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


/// `op` 若是寄存器拷贝（`addi rd, rs, 0` / `fsgnj.d rd, rs, rs`），它的源
fn copy_src(ssa: &SsaCfg<'_>, op: OpId) -> Option<ValueId> {
    if let Some(a) = ssa.get::<riscv::Addi>(op) {
        return matches!(a.imm, Lo12::Imm(0)).then_some(a.rs1);
    }
    let a = ssa.get::<riscv::FsgnjD>(op)?;
    (a.rs1 == a.rs2).then_some(a.rs1)
}

/// 可分配的寄存器：调用者保存的（先用）与被调用者保存的；`s0` 只在不作帧指针时可用
fn pool(class: Class, with_s0: bool) -> (Vec<u8>, Vec<u8>) {
    match class {
        Class::X => {
            let caller = vec![10, 11, 12, 13, 14, 15, 16, 17, 29, 30];
            let mut callee = vec![9, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27];
            if with_s0 {
                callee.push(FP);
            }
            (caller, callee)
        }
        Class::F => (vec![3, 4, 5, 6, 7, 10, 11, 12, 13, 14, 15, 16, 17, 28, 29, 30, 31], vec![8, 9, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27]),
    }
}

/// 寄存器类 `class` 的物理寄存器 `n` 的类型
fn phys(class: Class, n: u8) -> Type<'static> {
    match class {
        Class::X => Gpr::x(n).into(),
        Class::F => Fpr::f(n).into(),
    }
}

/// 值放在哪
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Loc {
    Reg(u8),
    Slot(i64),
}

/// 一个虚拟值的区间（外包）
struct Interval {
    v: ValueId,
    class: Class,
    start: u32,
    end: u32,
    /// 区间里有调用
    cross: bool,
}

/// 并行拷贝里一次寄存器间的移动
struct Move {
    /// 第几个形参
    k: usize,
    class: Class,
    dst: u8,
    src: ValueId,
    src_reg: u8,
}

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
    /// 虚拟值放在哪
    locs: BTreeMap<ValueId, Loc>,
    /// 槽区已用的字节数
    used: i64,
}

impl<'s, 'a> Func<'s, 'a> {
    fn new(ssa: &'s mut SsaCfg<'a>, dialects: &'s Dialects, region: RegionId) -> Self {
        let sp1 = ssa.forward(Gpr::x(SP).into());
        Self { ssa, dialects, region, sp1, locs: BTreeMap::new(), used: 0 }
    }

    fn run(mut self) -> Result<(), String> {
        let entry = self.ssa.blocks(self.region)[0];
        let sp_in = self.live_in(entry, Class::X, SP);
        self.outgoing_args(sp_in)?;
        self.rematerialize_auipc();
        self.localize_physical(entry, sp_in);
        let frame = self.frame_extent(sp_in)?;
        // 帧对象、栈上传进来的实参经帧指针访问（先用占位值，序言里定义）
        let fp = self.ssa.has_uses(sp_in).then(|| {
            let fp = self.ssa.forward(Gpr::x(FP).into());
            self.ssa.replace_all_uses(sp_in, fp);
            fp
        });
        self.split_arg_edges()?;
        let saved = self.allocate(fp.is_none());
        for (&v, &l) in &self.locs {
            if let Loc::Reg(n) = l {
                let (class, _) = reg_of(self.ssa.value_type(v)).expect("虚拟寄存器值");
                self.ssa.set_value_type(v, phys(class, n));
            }
        }
        self.spill_code()?;
        self.pass_args()?;

        // 帧：溢出槽 + 被调用者保存寄存器 + 调用方的 s0 + 帧对象
        let mut saves: Vec<(Class, u8, i64)> = Vec::new();
        for (class, n) in saved {
            saves.push((class, n, self.new_slot()));
        }
        let s0_slot = fp.map(|_| self.new_slot());
        let n = (self.used + frame + 15) / 16 * 16;
        let mut c = Cursor { at: At::Start(entry) };
        let sp1 = if n == 0 {
            self.ssa.define(self.sp1, sp_in);
            self.sp1 = sp_in;
            self.ret_fixups(n, &saves, s0_slot);
            self.drop_self_copies();
            return Ok(());
        } else if fits12(-n) {
            self.put(&mut c, &riscv::Addi { rs1: sp_in, rd: Gpr::x(SP), imm: Lo12::Imm(-n) })
        } else {
            let k = self.li(&mut c, n);
            self.put(&mut c, &riscv::Sub { rs1: sp_in, rs2: k, rd: Gpr::x(SP) })
        };
        let sp1 = self.ssa.result(sp1, 0);
        self.ssa.define(self.sp1, sp1);
        self.sp1 = sp1;
        for &(class, r, slot) in &saves {
            let v = self.live_in(entry, class, r);
            self.store(&mut c, v, slot)?;
        }
        if let (Some(fp), Some(slot)) = (fp, s0_slot) {
            let s0_in = self.live_in(entry, Class::X, FP);
            self.store(&mut c, s0_in, slot)?;
            let new = self.offset(&mut c, sp1, n, FP);
            self.ssa.define(fp, new);
        }
        self.ret_fixups(n, &saves, s0_slot);
        self.drop_self_copies();
        Ok(())
    }

    /// 返回前：返回地址拷进 ra（它可能在要恢复的寄存器里），恢复被调用者保存寄存器、s0、sp（帧大小 `n`）
    fn ret_fixups(&mut self, n: i64, saves: &[(Class, u8, i64)], s0_slot: Option<i64>) {
        let sp1 = self.sp1;
        let rets: Vec<OpId> = self.ops().into_iter().filter(|&o| self.ssa.name(o) == "riscv.jr").collect();
        for r in rets {
            let mut c = Cursor { at: At::Before(r) };
            let target = self.ssa.operand(r, 0);
            if reg_of(self.ssa.value_type(target)) != Some((Class::X, Some(1))) {
                let o = self.put(&mut c, &riscv::Addi { rs1: target, rd: Gpr::RA, imm: Lo12::Imm(0) });
                let ra = self.ssa.result(o, 0);
                self.ssa.set_operand(r, 0, ra);
            }
            for &(class, reg, slot) in saves {
                self.load(&mut c, class, slot, Some(reg));
            }
            if let Some(slot) = s0_slot {
                self.load(&mut c, Class::X, slot, Some(FP));
            }
            if n != 0 {
                self.offset(&mut c, sp1, n, SP);
            }
        }
    }

    /// 源与目标是同一个物理寄存器的拷贝：使用者改用源，拷贝删掉
    fn drop_self_copies(&mut self) {
        for o in self.ops() {
            let Some(src) = copy_src(self.ssa, o) else { continue };
            let dst = self.ssa.result(o, 0);
            let (Some(a), Some(b)) = (reg_of(self.ssa.value_type(src)), reg_of(self.ssa.value_type(dst))) else { continue };
            if a == b && a.1.is_some() {
                self.ssa.replace_all_uses(dst, src);
                self.ssa.erase(o);
            }
        }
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

    /// 入口块里物理寄存器 `class`/`n` 的 live-in（没有就添一个入口块参数）
    fn live_in(&mut self, entry: BlockId, class: Class, n: u8) -> ValueId {
        if let Some(&v) = self.ssa.args(entry).iter().find(|&&v| reg_of(self.ssa.value_type(v)) == Some((class, Some(n)))) {
            return v;
        }
        self.ssa.add_arg(entry, phys(class, n), None)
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

    /// 从槽 `off` 读出类为 `class` 的值到物理寄存器 `rd`
    fn load(&mut self, c: &mut Cursor, class: Class, off: i64, rd: Option<u8>) -> ValueId {
        let (base, off) = self.addr(c, off);
        let o = match class {
            Class::X => self.put(c, &riscv::Ld { rs1: base, rd: Gpr { num: rd }, offset: Lo12::Imm(off) }),
            Class::F => self.put(c, &riscv::Fld { rs1: base, rd: Fpr { num: rd }, offset: Lo12::Imm(off) }),
        };
        self.ssa.result(o, 0)
    }

    /// 把 `v` 存进槽 `off`
    fn store(&mut self, c: &mut Cursor, v: ValueId, off: i64) -> Result<(), String> {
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

    /// 物理寄存器间的拷贝：`dst = src`
    fn mv(&mut self, c: &mut Cursor, class: Class, dst: u8, src: ValueId) -> ValueId {
        let o = match class {
            Class::X => self.put(c, &riscv::Addi { rs1: src, rd: Gpr::x(dst), imm: Lo12::Imm(0) }),
            Class::F => self.put(c, &riscv::FsgnjD { rs1: src, rs2: src, rd: Fpr::f(dst) }),
        };
        self.ssa.result(o, 0)
    }

    /// 调用时栈上的实参：选指令用 `addi sp, sp, 0`（结果是 `sp`）标出"调用时的 sp"，这里换成序言之后的 `sp`，
    /// 并在槽区最下面留出实参区（取各处最大的偏移）
    fn outgoing_args(&mut self, sp_in: ValueId) -> Result<(), String> {
        let marks: Vec<OpId> = self
            .ssa
            .uses(sp_in)
            .iter()
            .map(|u| u.op)
            .filter(|&o| {
                copy_src(self.ssa, o) == Some(sp_in) && reg_of(self.ssa.value_type(self.ssa.result(o, 0))) == Some((Class::X, Some(SP)))
            })
            .collect();
        let mut size = 0i64;
        for m in marks {
            let r = self.ssa.result(m, 0);
            for u in self.ssa.uses(r) {
                let off = imm_of(self.ssa, u.op).ok_or_else(|| format!("`{}` 用到调用时的 `sp` 的方式不认识", self.ssa.name(u.op)))?;
                size = size.max(off + 8);
            }
            self.ssa.replace_all_uses(r, self.sp1);
            self.ssa.erase(m);
        }
        self.used = self.used.max((size + 15) / 16 * 16);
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
        // 没有调用时 ra 不会被覆盖（也不参与分配），跨块用也不必拷
        let calls = self.ops().into_iter().any(|o| matches!(self.ssa.name(o), "riscv.call" | "riscv.jalr"));
        for (v, b, def) in defs {
            let Some((class, Some(n))) = reg_of(self.ssa.value_type(v)) else { continue };
            if v == sp_in || (class == Class::X && (n == 0 || (n == 1 && !calls))) || !self.ssa.has_uses(v) || self.is_local(v, b, def, class, n) {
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
    fn frame_extent(&self, sp_in: ValueId) -> Result<i64, String> {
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

    /// 第 3 步：带实参的 `bcond` 边拆出一个块，实参改由新块的 `j` / `fallthrough` 传
    fn split_arg_edges(&mut self) -> Result<(), String> {
        for b in self.ssa.blocks(self.region).to_vec() {
            let Some(t) = self.ssa.block_ops(b).last() else { continue };
            match self.ssa.name(t) {
                "riscv.j" | "riscv.fallthrough" => {}
                "riscv.bcond" => {
                    let Some(mut br) = self.ssa.get::<riscv::Bcond>(t) else { continue };
                    if br.dest_args.is_empty() && br.fall_args.is_empty() {
                        continue;
                    }
                    if !br.dest_args.is_empty() {
                        let e = self.ssa.add_block(self.region);
                        let mut c = Cursor { at: At::End(e) };
                        self.put(&mut c, &riscv::J { dest: br.dest, dest_args: core::mem::take(&mut br.dest_args) });
                        br.dest = e;
                    }
                    if !br.fall_args.is_empty() {
                        // 落空的后继须紧跟在后：新块插在本块之后，再落空到原来的后继
                        let at = self.ssa.blocks(self.region).iter().position(|&x| x == b).expect("本 region 的块");
                        let e = self.ssa.insert_block(self.region, at + 1);
                        let mut c = Cursor { at: At::End(e) };
                        self.put(&mut c, &riscv::Fallthrough { dest: br.fall, dest_args: core::mem::take(&mut br.fall_args) });
                        br.fall = e;
                    }
                    self.ssa.update(t, &br).map_err(|e| format!("{e:?}"))?;
                }
                name => {
                    if self.ssa.successors(t).iter().any(|&s| !self.ssa.args(s).is_empty()) {
                        return Err(format!("`{name}` 给后继传参，还不支持"));
                    }
                }
            }
        }
        Ok(())
    }

    /// 第 4 步：线性扫描。结果记进 `locs`；返回用到的被调用者保存寄存器
    fn allocate(&mut self, with_s0: bool) -> BTreeSet<(Class, u8)> {
        let ssa = &*self.ssa;
        let blocks = ssa.blocks(self.region).to_vec();
        // 编号
        let mut index: BTreeMap<OpId, u32> = BTreeMap::new();
        let mut range: Vec<(u32, u32)> = Vec::with_capacity(blocks.len());
        let mut i = 0u32;
        for &b in &blocks {
            let first = i;
            for o in ssa.block_ops(b) {
                index.insert(o, i);
                i += 1;
            }
            range.push((2 * first, (2 * i).max(2 * first + 1) - 1));
        }
        let bindex: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(k, &b)| (b, k)).collect();
        // 虚拟值
        let virt = |v: ValueId| matches!(reg_of(ssa.value_type(v)), Some((_, None)));
        let mut vals: Vec<ValueId> = Vec::new();
        for &b in &blocks[1..] {
            vals.extend(ssa.args(b).iter().copied().filter(|&a| virt(a)));
        }
        for &b in &blocks {
            for o in ssa.block_ops(b) {
                vals.extend(ssa.results(o).iter().copied().filter(|&r| virt(r)));
            }
        }
        let vid: BTreeMap<ValueId, usize> = vals.iter().enumerate().map(|(k, &v)| (v, k)).collect();
        let words = vals.len().div_ceil(64).max(1);
        let set = |s: &mut [u64], k: usize| s[k / 64] |= 1 << (k % 64);
        let has = |s: &[u64], k: usize| s[k / 64] >> (k % 64) & 1 == 1;
        // 各块的 gen / kill 与后继
        let mut gen_ = vec![vec![0u64; words]; blocks.len()];
        let mut kill = vec![vec![0u64; words]; blocks.len()];
        let mut succ: Vec<Vec<usize>> = vec![Vec::new(); blocks.len()];
        for (k, &b) in blocks.iter().enumerate() {
            for a in ssa.args(b) {
                if let Some(&x) = vid.get(a) {
                    set(&mut kill[k], x);
                }
            }
            for o in ssa.block_ops(b) {
                for v in ssa.operands(o) {
                    if let Some(&x) = vid.get(v)
                        && !has(&kill[k], x)
                    {
                        set(&mut gen_[k], x);
                    }
                }
                for r in ssa.results(o) {
                    if let Some(&x) = vid.get(r) {
                        set(&mut kill[k], x);
                    }
                }
            }
            if let Some(t) = ssa.block_ops(b).last() {
                succ[k] = ssa.successors(t).iter().filter_map(|s| bindex.get(s).copied()).collect();
            }
        }
        // 活跃性：迭代到不动点
        let mut live_in = gen_.clone();
        let mut live_out = vec![vec![0u64; words]; blocks.len()];
        loop {
            let mut changed = false;
            for k in (0..blocks.len()).rev() {
                let mut out = vec![0u64; words];
                for &s in &succ[k] {
                    for w in 0..words {
                        out[w] |= live_in[s][w];
                    }
                }
                let inn: Vec<u64> = (0..words).map(|w| gen_[k][w] | (out[w] & !kill[k][w])).collect();
                if inn != live_in[k] || out != live_out[k] {
                    changed = true;
                    live_in[k] = inn;
                    live_out[k] = out;
                }
            }
            if !changed {
                break;
            }
        }
        // 区间
        let mut start = vec![u32::MAX; vals.len()];
        let mut end = vec![0u32; vals.len()];
        let mut touch = |x: usize, p: u32| {
            start[x] = start[x].min(p);
            end[x] = end[x].max(p);
        };
        let mut calls: Vec<u32> = Vec::new();
        // 物理寄存器值占用的区间：（类, 寄存器, 起, 止）
        let mut fixed: Vec<(Class, u8, u32, u32)> = Vec::new();
        let mut fix = |v: ValueId, def: u32| {
            if let Some((class, Some(n))) = reg_of(ssa.value_type(v)) {
                let last = ssa.uses(v).iter().filter_map(|u| index.get(&u.op)).map(|&i| 2 * i).max().unwrap_or(def).max(def);
                fixed.push((class, n, def, last));
            }
        };
        for &a in ssa.args(blocks[0]) {
            fix(a, 0);
        }
        for (k, &b) in blocks.iter().enumerate() {
            let (from, to) = range[k];
            for x in 0..vals.len() {
                if has(&live_in[k], x) {
                    touch(x, from);
                }
                if has(&live_out[k], x) {
                    touch(x, to);
                }
            }
            for a in ssa.args(b) {
                if let Some(&x) = vid.get(a) {
                    touch(x, from);
                }
            }
            for o in ssa.block_ops(b) {
                let i = index[&o];
                for v in ssa.operands(o) {
                    if let Some(&x) = vid.get(v) {
                        touch(x, 2 * i);
                    }
                }
                for &r in ssa.results(o) {
                    match vid.get(&r) {
                        Some(&x) => touch(x, 2 * i + 1),
                        None => fix(r, 2 * i + 1),
                    }
                }
                if matches!(ssa.name(o), "riscv.call" | "riscv.jalr") {
                    calls.push(2 * i + 1);
                }
            }
        }
        let mut intervals: Vec<Interval> = Vec::with_capacity(vals.len());
        for (x, &v) in vals.iter().enumerate() {
            let (class, _) = reg_of(ssa.value_type(v)).expect("虚拟寄存器值");
            let (s, e) = (start[x], end[x].max(start[x]));
            let k = calls.partition_point(|&c| c <= s);
            let cross = calls.get(k).is_some_and(|&c| c < e);
            intervals.push(Interval { v, class, start: s, end: e, cross });
        }
        intervals.sort_by_key(|i| (i.start, i.end));

        // 分配
        let blocked = |class: Class, r: u8, s: u32, e: u32| fixed.iter().any(|&(c, n, fs, fe)| c == class && n == r && fs <= e && s <= fe);
        let mut locs: BTreeMap<ValueId, Loc> = BTreeMap::new();
        let mut saved: BTreeSet<(Class, u8)> = BTreeSet::new();
        // 活跃区间：（止, 值, 类, 寄存器）
        let mut active: Vec<(u32, ValueId, Class, u8)> = Vec::new();
        let mut spilled: Vec<ValueId> = Vec::new();
        for it in &intervals {
            // 没人用的整数结果写 x0
            if it.class == Class::X && ssa.defining_op(it.v).is_some() && !ssa.has_uses(it.v) {
                locs.insert(it.v, Loc::Reg(0));
                continue;
            }
            active.retain(|a| a.0 >= it.start);
            let (caller, callee) = pool(it.class, with_s0);
            let order: Vec<u8> = if it.cross { callee.clone() } else { caller.iter().chain(&callee).copied().collect() };
            let is_free = |r: u8| order.contains(&r) && !active.iter().any(|a| a.2 == it.class && a.3 == r) && !blocked(it.class, r, it.start, it.end);
            // 拷贝两端尽量同一个寄存器：定义它的拷贝的源、拷贝它的目标
            let mut hints: Vec<u8> = Vec::new();
            if let Some(d) = ssa.defining_op(it.v)
                && let Some(src) = copy_src(ssa, d)
            {
                match (locs.get(&src).copied(), reg_of(ssa.value_type(src))) {
                    (Some(Loc::Reg(r)), _) | (None, Some((_, Some(r)))) => hints.push(r),
                    _ => {}
                }
            }
            for u in ssa.uses(it.v) {
                if copy_src(ssa, u.op).is_some()
                    && let Some(&r) = ssa.results(u.op).first()
                    && let Some((_, Some(n))) = reg_of(ssa.value_type(r))
                {
                    hints.push(n);
                }
            }
            let free = hints.iter().copied().find(|&r| is_free(r)).or_else(|| order.iter().copied().find(|&r| is_free(r)));
            let reg = match free {
                Some(r) => Some(r),
                None => {
                    // 溢出终点最远的（寄存器得能给当前区间用）
                    let victim = active
                        .iter()
                        .enumerate()
                        .filter(|(_, a)| a.2 == it.class && order.contains(&a.3) && !blocked(it.class, a.3, it.start, it.end))
                        .max_by_key(|(_, a)| a.0)
                        .map(|(k, a)| (k, *a));
                    match victim {
                        Some((k, a)) if a.0 > it.end => {
                            active.remove(k);
                            locs.remove(&a.1);
                            spilled.push(a.1);
                            Some(a.3)
                        }
                        _ => None,
                    }
                }
            };
            match reg {
                Some(r) => {
                    locs.insert(it.v, Loc::Reg(r));
                    active.push((it.end, it.v, it.class, r));
                    if callee.contains(&r) {
                        saved.insert((it.class, r));
                    }
                }
                None => spilled.push(it.v),
            }
        }
        self.locs = locs;
        for v in spilled {
            let s = self.new_slot();
            self.locs.insert(v, Loc::Slot(s));
        }
        saved
    }

    /// 第 5 步前半：溢出的值用前读、定义后存（分支的实参留给 [`Func::pass_args`]）
    fn spill_code(&mut self) -> Result<(), String> {
        for o in self.ops() {
            if matches!(self.ssa.name(o), "riscv.j" | "riscv.fallthrough") {
                continue;
            }
            // 操作数：同一个值只读一次
            let mut got: Vec<(ValueId, ValueId)> = Vec::new();
            let (mut xi, mut fi) = (0usize, 0usize);
            let operands = self.ssa.operands(o).to_vec();
            let mut c = Cursor { at: At::Before(o) };
            for (i, v) in operands.into_iter().enumerate() {
                let Some(&Loc::Slot(s)) = self.locs.get(&v) else { continue };
                let nv = match got.iter().find(|(old, _)| *old == v) {
                    Some(&(_, nv)) => nv,
                    None => {
                        let (class, _) = reg_of(self.ssa.value_type(v)).expect("寄存器值");
                        let rd = match class {
                            Class::X => XTMP.get(xi).copied(),
                            Class::F => FTMP.get(fi).copied(),
                        };
                        let Some(rd) = rd else {
                            return Err(format!("`{}` 溢出的操作数超过 3 个", self.ssa.name(o)));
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
                let Some(&Loc::Slot(s)) = self.locs.get(&r) else { continue };
                let (class, _) = reg_of(self.ssa.value_type(r)).expect("寄存器值");
                let n = match class {
                    Class::X => XTMP.get(xi).copied(),
                    Class::F => FTMP.get(fi).copied(),
                }
                .ok_or("溢出的结果太多")?;
                match class {
                    Class::X => xi += 1,
                    Class::F => fi += 1,
                }
                self.ssa.set_value_type(r, phys(class, n));
                self.store(&mut c, r, s)?;
            }
        }
        Ok(())
    }

    /// 第 5 步后半：`j` / `fallthrough` 前的并行拷贝；溢出的形参删掉
    fn pass_args(&mut self) -> Result<(), String> {
        let mut with_args: BTreeSet<BlockId> = BTreeSet::new();
        for b in self.ssa.blocks(self.region).to_vec() {
            let Some(t) = self.ssa.block_ops(b).last() else { continue };
            let (dest, srcs) = match self.ssa.name(t) {
                "riscv.j" => match self.ssa.get::<riscv::J>(t) {
                    Some(j) => (j.dest, j.dest_args),
                    None => continue,
                },
                "riscv.fallthrough" => match self.ssa.get::<riscv::Fallthrough>(t) {
                    Some(j) => (j.dest, j.dest_args),
                    None => continue,
                },
                _ => continue,
            };
            if srcs.is_empty() {
                continue;
            }
            with_args.insert(dest);
            let kept = self.parallel_copy(t, dest, &srcs)?;
            match self.ssa.name(t) {
                "riscv.j" => self.ssa.update(t, &riscv::J { dest, dest_args: kept }),
                _ => self.ssa.update(t, &riscv::Fallthrough { dest, dest_args: kept }),
            }
            .map_err(|e| format!("{e:?}"))?;
        }
        for b in with_args {
            let args = self.ssa.args(b).to_vec();
            for (i, a) in args.into_iter().enumerate().rev() {
                if matches!(self.locs.get(&a), Some(Loc::Slot(_))) {
                    self.ssa.erase_arg(b, i);
                }
            }
        }
        Ok(())
    }

    /// 值 `v` 在哪：寄存器（类、编号）或栈槽
    fn place(&self, v: ValueId) -> Result<(Class, Loc), String> {
        let (class, num) = reg_of(self.ssa.value_type(v)).ok_or("实参不是寄存器值")?;
        match (self.locs.get(&v), num) {
            (Some(&l), _) => Ok((class, l)),
            (None, Some(n)) => Ok((class, Loc::Reg(n))),
            (None, None) => Err("实参是没分配的虚拟寄存器值".into()),
        }
    }

    /// 在分支 `t` 前把实参 `srcs` 并行地放到 `dest` 的形参处；返回留在寄存器里的形参对应的新实参
    fn parallel_copy(&mut self, t: OpId, dest: BlockId, srcs: &[ValueId]) -> Result<Vec<ValueId>, String> {
        let args = self.ssa.args(dest).to_vec();
        if args.len() != srcs.len() {
            return Err("实参与形参个数不同".into());
        }
        let mut c = Cursor { at: At::Before(t) };
        let mut out: Vec<Option<ValueId>> = vec![None; args.len()];
        let mut moves: Vec<Move> = Vec::new();
        let mut loads: Vec<(usize, Class, u8, i64)> = Vec::new();
        // 先存进溢出的形参（读的是还没被覆盖的寄存器）
        for (k, (&a, &s)) in args.iter().zip(srcs).enumerate() {
            let (class, dst) = self.place(a)?;
            let (_, src) = self.place(s)?;
            match (dst, src) {
                (Loc::Slot(d), Loc::Reg(_)) => self.store(&mut c, s, d)?,
                (Loc::Slot(d), Loc::Slot(o)) => {
                    let scratch = if class == Class::X { XTMP[0] } else { FTMP[0] };
                    let v = self.load(&mut c, class, o, Some(scratch));
                    self.store(&mut c, v, d)?;
                }
                (Loc::Reg(d), Loc::Reg(m)) if d == m => out[k] = Some(s),
                (Loc::Reg(d), Loc::Reg(m)) => moves.push(Move { k, class, dst: d, src: s, src_reg: m }),
                (Loc::Reg(d), Loc::Slot(o)) => loads.push((k, class, d, o)),
            }
        }
        // 寄存器间：目标不再被别的移动读时先移；成环时借临时寄存器
        while !moves.is_empty() {
            let ready = moves.iter().position(|p| !moves.iter().any(|q| q.class == p.class && q.src_reg == p.dst));
            match ready {
                Some(i) => {
                    let p = moves.remove(i);
                    out[p.k] = Some(self.mv(&mut c, p.class, p.dst, p.src));
                }
                None => {
                    let (class, reg, src) = (moves[0].class, moves[0].src_reg, moves[0].src);
                    let scratch = if class == Class::X { XTMP[0] } else { FTMP[0] };
                    let tmp = self.mv(&mut c, class, scratch, src);
                    for q in moves.iter_mut().filter(|q| q.class == class && q.src_reg == reg) {
                        q.src = tmp;
                        q.src_reg = scratch;
                    }
                }
            }
        }
        for (k, class, d, o) in loads {
            out[k] = Some(self.load(&mut c, class, o, Some(d)));
        }
        Ok(args.iter().zip(out).filter(|(a, _)| matches!(self.locs.get(a), Some(Loc::Reg(_)))).filter_map(|(_, v)| v).collect())
    }
}
