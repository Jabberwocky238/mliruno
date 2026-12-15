//! 寄存器分配与栈帧的通用部分，不是 pass。分配交给 regalloc2（Ion）；各目标（`riscv_regalloc.rs`、`aarch64_regalloc.rs`）
//! 只给三样：
//!
//! - 寄存器表 [`RegFile`]（数据）：每类寄存器里调用者保存的（先用）与被调用者保存的，sp / 帧指针 / 返回地址的编号；
//! - op 角色表 [`Roles`]（op 结构体实现 [`MachineOp`]，登记即 `add`）：拷贝、读改写绑定的 operand、调用、返回、
//!   落空的后继、相对 sp 的偏移；跳转传给各后继的实参用行为"分支"（[`BranchTable::machine`]）；
//! - 发射 [`Isa`]：寄存器类型的读写，拷贝、读写栈槽、调 sp、无条件跳转 / 落空怎么出指令。
//!
//! 对每个有函数体的 `func.func`（跑在选指令之后）：
//! 1. 目标预处理（[`Isa::prepare`]，如 riscv 的 `auipc` 重算）；调用时栈上的实参区、帧对象的大小。
//! 2. 拆边：多后继的跳转里，带实参的边与通往多前驱块的边（关键边）各拆出一个块，由无条件跳转 / 落空过去。
//! 3. 交给 regalloc2（[`Prog`]）：寄存器类型的值是 vreg；物理寄存器的值（实参、返回值、调用的隐式结果等）是固定约束，
//!    不可分配的寄存器（零寄存器、sp、帧指针等）的值不参与；读改写的结果复用绑定的 operand；调用破坏调用者保存的寄存器。
//! 4. 按结果改 IR（[`Func::rewrite`]）：按逆后序逐块记"每个位置（寄存器 / 栈槽）放着哪些 vreg、对应 IR 里哪个值"，
//!    regalloc2 的搬运落成拷贝 / 读写栈槽，operand 换成所在寄存器里的值，结果的类型换成分到的寄存器；
//!    之后删掉块参数与跳转实参（值已经在该在的寄存器里）。没人用的结果写"丢弃"寄存器（[`ClassRegs::sink`]）。
//!    目标给了 [`Isa::spill_class`] 时，整数的溢出槽先放进那类里函数没用到的寄存器（[`Func::spill_regs`]），搬运是跨类拷贝。
//! 5. 栈帧（`N` 为 16 的倍数，`sp1 = sp_in - N`）：`[sp1, sp1 + O)` 是调用时栈上实参区（选指令用"sp 拷到 sp"
//!    标出"调用时的 sp"），之后是溢出槽、用到的被调用者保存寄存器与调用方的帧指针；`[sp_in - A, sp_in)` 是选指令放好的
//!    帧对象（`sp_in - 偏移`）。函数里用到 `sp_in` 的地方（帧对象、栈上传进来的实参）换成帧指针 `fp = sp_in`；
//!    返回前把返回地址拷进返回地址寄存器，恢复被调用者保存寄存器、帧指针与 sp。没用到 `sp_in` 就不用帧指针。

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, FunctionType, IntoStatic, Op, OpId, RegionId, Type, ValueId};
use mlirformat::dialects::func;
use mlirformat::{At, Dialects, Mapping, SsaCfg};
use regalloc2::{Algorithm, Allocation, Edit, InstOrEdit, MachineEnv, Output, PReg, PRegSet, RegClass, RegallocOptions, VReg};

use super::block_freq::BlockFreq;
use super::dominance::Dominators;
use super::machine::Roles;
use super::regalloc_prog::{Prog, Slot};
use crate::BranchTable;

/// 往 `at` 处依次插 op：`Before` 一直插在那个 op 前，其余插在上一个插入的 op 后
pub(super) struct Cursor {
    pub(super) at: At,
}

/// 改 IR 用的上下文
pub(super) struct Cx<'s, 'a> {
    pub(super) ssa: &'s mut SsaCfg<'a>,
    dialects: &'s Dialects,
}

impl<'s, 'a> Cx<'s, 'a> {
    pub(super) fn new(ssa: &'s mut SsaCfg<'a>, dialects: &'s Dialects) -> Self {
        Self { ssa, dialects }
    }

    /// 在 `c` 处插 op `t`
    pub(super) fn put<T: Op<'a>>(&mut self, c: &mut Cursor, t: &T) -> OpId {
        let name = format!("{}.{}", T::DIALECT, T::NAME);
        let mut st = t.state();
        st.kind = self.dialects.kind_of(&name);
        let op = self.ssa.create(name, st);
        self.ssa.op_mut(op).insert(c.at);
        match c.at {
            At::Before(_) | At::End(_) => {}
            At::Start(_) | At::After(_) => c.at = At::After(op),
        }
        op
    }

    /// 在 `c` 处插单结果的 op `t`，返回结果
    pub(super) fn val<T: Op<'a>>(&mut self, c: &mut Cursor, t: &T) -> ValueId {
        let o = self.put(c, t);
        self.ssa.op(o).result(0)
    }
}

/// 一类寄存器
pub(super) struct ClassRegs {
    pub(super) class: RegClass,
    /// 可分配的调用者保存的寄存器（先用；调用会破坏它们）
    pub(super) caller: Vec<u8>,
    /// 可分配的被调用者保存的寄存器（用到的在序言里保存）
    pub(super) callee: Vec<u8>,
    /// 没人用的结果可写的寄存器（riscv 的 `x0`）
    pub(super) sink: Option<u8>,
    /// 这类寄存器值的缺省类型（编号由 [`Isa::assign`] 换）：live-in、栈帧用
    pub(super) ty: Type<'static>,
}

/// 目标的寄存器表。不在 `caller` / `callee` 里的寄存器不参与分配，它们的值原样留着
pub(super) struct RegFile {
    pub(super) classes: Vec<ClassRegs>,
    /// 栈指针、帧指针、返回地址寄存器（都在 `RegClass::Int`；x86 的返回地址在栈上，没有返回地址寄存器）
    pub(super) sp: u8,
    pub(super) fp: u8,
    pub(super) lr: Option<u8>,
}

impl RegFile {
    /// 通用寄存器 `n` 当调用者保存寄存器分配
    fn lend(&mut self, n: u8) {
        if let Some(k) = self.classes.iter_mut().find(|k| k.class == RegClass::Int)
            && !k.caller.contains(&n)
        {
            k.caller.push(n);
        }
    }

    fn class(&self, c: RegClass) -> Option<&ClassRegs> {
        self.classes.iter().find(|k| k.class == c)
    }

    /// 寄存器 `c` / `n` 参与分配
    pub(super) fn allocatable(&self, c: RegClass, n: u8) -> bool {
        self.class(c).is_some_and(|k| k.caller.contains(&n) || k.callee.contains(&n))
    }

    fn is_callee(&self, c: RegClass, n: u8) -> bool {
        self.class(c).is_some_and(|k| k.callee.contains(&n))
    }

    /// 调用破坏的（可分配的调用者保存的）寄存器
    pub(super) fn clobbered_by_call(&self) -> PRegSet {
        let mut s = PRegSet::empty();
        for k in &self.classes {
            for &n in &k.caller {
                s.add(PReg::new(usize::from(n), k.class));
            }
        }
        s
    }

    fn env(&self) -> MachineEnv {
        let mut preferred = [PRegSet::empty(); 3];
        let mut non_preferred = [PRegSet::empty(); 3];
        for k in &self.classes {
            for &n in &k.caller {
                preferred[k.class as usize].add(PReg::new(usize::from(n), k.class));
            }
            for &n in &k.callee {
                non_preferred[k.class as usize].add(PReg::new(usize::from(n), k.class));
            }
        }
        MachineEnv { preferred_regs_by_class: preferred, non_preferred_regs_by_class: non_preferred, scratch_by_class: [None; 3], fixed_stack_slots: Vec::new() }
    }
}

/// 目标的发射：寄存器类型，以及分配之后要补的指令怎么出
pub(super) trait Isa {
    /// 寄存器表；`with_fp`：帧指针可分配（函数没用到帧指针）
    fn regs(&self, with_fp: bool) -> RegFile;
    /// 函数 `region` 用的寄存器表（缺省同 [`Isa::regs`]；aarch64 在有向量值时不用只保存低半的 v8–v15）
    fn regs_in(&self, _ssa: &SsaCfg<'_>, _region: RegionId, with_fp: bool) -> RegFile {
        self.regs(with_fp)
    }
    /// op 角色表
    fn roles(&self) -> &Roles;
    /// 值的寄存器：类与物理编号（`None` 为虚拟）；不是寄存器为 `None`
    fn reg_of(&self, t: &Type<'_>) -> Option<(RegClass, Option<u8>)>;
    /// 把寄存器类型 `t` 换成物理寄存器 `n`（保留位宽等其余信息）
    fn assign(&self, t: &Type<'_>, n: u8) -> Type<'static>;
    /// 预处理
    fn prepare(&self, _cx: &mut Cx<'_, '_>, _region: RegionId) {}
    /// 物理寄存器间的拷贝：寄存器 `dst` = `src`（类型同 `src`）
    fn mv(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, src: ValueId, dst: u8) -> ValueId;
    /// 从 `base + off` 读出类型为 `ty` 的值到寄存器 `rd`
    fn load(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, ty: &Type<'_>, base: ValueId, off: i64, rd: u8) -> ValueId;
    /// 把 `v` 存到 `base + off`（槽的大小见 [`Isa::slot_units`]）
    fn store(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, v: ValueId, base: ValueId, off: i64);
    /// 溢出：把 `v` 写进它的溢出槽（缺省同 [`Isa::store`]）。同一个槽先后放共用一个位置的几个值（跳转实参与块参数，
    /// 如向量累加器的初值是 64 位的 `d`、块参数是 128 位的 `q`），写入要写满之后按最宽的值读回的宽度
    fn spill(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, v: ValueId, base: ValueId, off: i64) {
        self.store(cx, c, v, base, off);
    }
    /// 寄存器类型 `t` 的字节数：从溢出槽读回时取共用这个位置的各值里最宽的类型
    fn reg_bytes(&self, _t: &Type<'_>) -> u32 {
        8
    }
    /// 把 `a`、`b` 存到相邻的两个 8 字节槽 `base + off`、`base + off + 8`（序言保存被调用者保存寄存器用；aarch64 用 `stp`）
    fn store_pair(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, a: ValueId, b: ValueId, base: ValueId, off: i64) {
        self.store(cx, c, a, base, off);
        self.store(cx, c, b, base, off + 8);
    }
    /// 从相邻的两个 8 字节槽读回通用寄存器 `ra`、`rb`（类型 `ty`；尾声恢复用；aarch64 用 `ldp`）
    fn load_pair(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, ty: &Type<'_>, base: ValueId, off: i64, ra: u8, rb: u8) {
        self.load(cx, c, ty, base, off, ra);
        self.load(cx, c, ty, base, off + 8, rb);
    }
    /// 通用寄存器 `rd = base + v`（`base` 是 sp 或帧指针等；`v` 可为负，可放不进立即数）
    fn add_const(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, base: ValueId, v: i64, rd: u8) -> ValueId;
    /// 不带实参地跳到 `dest`（`fall`：落空，`dest` 紧跟在后）
    fn jump(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, dest: BlockId, fall: bool);
    /// 这一类寄存器的溢出槽占几个 8 字节单元（x86 的 xmm 放 128 位向量，占 2 个）
    fn slot_units(&self, _class: RegClass) -> usize {
        1
    }
    /// 整数的溢出槽改放进函数没用到的这一类寄存器（不读写内存）；`None` 不做
    fn spill_class(&self) -> Option<RegClass> {
        None
    }
    /// 跨类拷贝（[`Isa::spill_class`] 用）：把 `src` 放进寄存器 `dst`，`ty` 为结果的类型（另一类）
    fn cross_mv(&self, _cx: &mut Cx<'_, '_>, _c: &mut Cursor, _src: ValueId, _ty: &Type<'_>, _dst: u8) -> ValueId {
        unreachable!("spill_class 为 None 时不跨类拷贝")
    }
    /// 进入函数时已经压在 `sp_in` 处的字节数（x86 `call` 压的返回地址为 8）：帧大小按 `sp_in - 帧大小` 16 字节对齐取
    /// 在 `c` 处把调用 `call` 改成尾调用（跳转，隐式读参数寄存器与读回的返回地址 `ra`）；不支持时返回 `false`
    fn tail_call(&self, _cx: &mut Cx<'_, '_>, _c: &mut Cursor, _call: OpId, _ra: Option<ValueId>) -> bool {
        false
    }
    /// 调用 `call` 能被 [`Isa::tail_call`] 改成尾调用
    fn can_tail_call(&self, _ssa: &SsaCfg<'_>, _call: OpId) -> bool {
        false
    }

    fn entry_pushed(&self) -> i64 {
        0
    }

    /// 在 `c` 处（序言之后）放上调用帧信息：CFA = sp + `cfa`，`saves` 为（类，寄存器，相对 CFA 的存放偏移）。
    /// 不出展开信息的目标 / 设置不出
    fn frame_info(&self, _cx: &mut Cx<'_, '_>, _c: &mut Cursor, _cfa: i64, _saves: &[(RegClass, u8, i64)]) {}

    /// 出调用帧信息（[`Isa::frame_info`] 会放上东西）：不返回的函数也要存返回地址
    fn unwind_info(&self) -> bool {
        false
    }
    /// 大偏移现算地址用的通用寄存器（平时不分配）：帧小、偏移都放得进立即数时借给分配器（[`LEND_SCRATCH`]）
    fn addr_scratch(&self) -> Option<u8> {
        None
    }
    /// 以 `base` 为基址、带立即数偏移的 op `op` 能改成以 `to` 为基址、偏移加 `delta`（[`REBASE_FRAME`]）；`apply` 时就地改写
    fn rebase(&self, _cx: &mut Cx<'_, '_>, _op: OpId, _base: ValueId, _to: ValueId, _delta: i64, _apply: bool) -> bool {
        false
    }
    /// `op` 的第 `i` 个 operand（不固定寄存器的）只能分到编号小于返回值的寄存器（2 的幂）
    fn use_limit(&self, _ssa: &SsaCfg<'_>, _op: OpId, _i: usize) -> Option<usize> {
        None
    }
    /// `op` 在调用之外额外破坏的通用寄存器
    fn clobbers(&self, _ssa: &SsaCfg<'_>, _op: OpId) -> Vec<u8> {
        Vec::new()
    }
    /// `op` 算的是（某值 + 立即数）时给出（那个值，立即数）（[`IV_REBASE`]）
    fn imm_offset(&self, _ssa: &SsaCfg<'_>, _op: OpId) -> Option<(ValueId, i64)> {
        None
    }
}

/// 跑在 `op` 里每个有函数体的 `func.func` 上；入口块添了 live-in 参数时签名跟着改。
/// `fast`：用 regalloc2 的 Fastalloc（O0：分配快、产物差些，同 LLVM `-O0` 的 fast 分配器），否则用 Ion
pub(super) fn run<I: Isa>(ssa: &mut SsaCfg<'_>, dialects: &Dialects, op: OpId, isa: &I, fast: bool) -> Result<(), String> {
    let algorithm = if fast { Algorithm::Fastalloc } else { Algorithm::Ion };
    let branches = BranchTable::machine();
    let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).name() == "func.func").collect();
    for f in funcs {
        let r = ssa.op(f).region(0);
        if ssa.region(r).blocks().is_empty() {
            continue;
        }
        Func::new(ssa, dialects, r, isa, &branches).run(algorithm)?;
        let entry = ssa.region(r).blocks()[0];
        let inputs: Vec<Type<'static>> = ssa.block(entry).args().iter().map(|&a| ssa.value(a).ty().clone().into_static()).collect();
        if let Some(mut func) = ssa.op(f).get::<func::FuncOp>() {
            func.function_type = Type::Function(Box::new(FunctionType { inputs, results: Vec::new() }));
            ssa.op_mut(f).update(&func).map_err(|e| format!("{e:?}"))?;
        }
    }
    Ok(())
}

/// 一个位置：寄存器或栈槽
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Loc {
    Reg(u8, u8),
    Slot(usize),
}

impl Loc {
    fn of(a: Allocation) -> Result<Self, String> {
        if let Some(r) = a.as_reg() {
            return Ok(Loc::Reg(r.class() as u8, r.hw_enc() as u8));
        }
        a.as_stack().map(|s| Loc::Slot(s.index())).ok_or_else(|| String::from("regalloc2 给了空的位置"))
    }
}

/// 一个位置里放着什么：哪些 vreg（块参数与传给它的实参可同在一处），在寄存器里时对应 IR 里的哪个值
#[derive(Clone)]
struct Held {
    vregs: Vec<VReg>,
    value: Option<ValueId>,
}

/// 各位置里放着什么
#[derive(Clone, Default)]
struct State {
    at: BTreeMap<Loc, Held>,
}

impl State {
    /// 寄存器 `l` 里 vreg `v` 对应的值
    fn value(&self, l: Loc, v: VReg) -> Result<ValueId, String> {
        match self.at.get(&l) {
            Some(h) if h.vregs.contains(&v) => h.value.ok_or_else(|| format!("{l:?} 是栈槽，不能直接当 operand")),
            _ => Err(format!("regalloc2 说 {v:?} 在 {l:?}，这里记的不是它")),
        }
    }
}

/// 一个函数的分配
/// 冷调用周围拆活跃区间（[`Func::split_around_calls`]）；验证完再打开
const SPLIT_CALLS: bool = false;
/// 分配前把块参数在新值定义之后的用处改成从新值算（[`Func::iv_rebase`]）；验证完再打开
const IV_REBASE: bool = true;
/// 分配后把回边上只有拷贝的边块并进前驱末尾（[`Func::sink_edge_copies`]）；验证完再打开
const EDGE_COPY_SINK: bool = true;
/// 调用之后重算"基址 + 常量"时，不含调用的循环里的用处在循环外（唯一进入前驱末尾）算一次（[`Func::remat_offsets`]）；验证完再打开
const REMAT_OFF_LOOP: bool = false;
/// 分配前把只作跳转实参的简单定义挪到终结符之前（[`Func::sink_edge_args`]）；验证完再打开
const EDGE_ARG_SINK: bool = false;
/// 分配前合并每条进边都传同一个值的两个块参数（[`Func::dedup_params`]）；验证完再打开
const PARAM_DEDUP: bool = false;
/// 分配后把小的返回块复制进无条件跳转到它的前驱（[`Func::tail_dup_ret`]）；验证完再打开
const TAIL_DUP_RET: bool = false;
/// 分配后把冷边块（拆边放的拷贝块、去向冷）挪到函数末尾（[`Func::sink_cold_edges`]）；验证完再打开
const COLD_EDGE_TO_END: bool = true;
/// 叶子函数的帧对象经 sp 访问、不建帧记录（[`Isa::rebase`]）；验证完再打开
const REBASE_FRAME: bool = false;
/// 调用所在块相对循环头的频率不超过这么多才算冷
const COLD_REL: f64 = 1.0 / 16.0;
/// 帧小时把现算地址的寄存器借给分配器（[`Isa::addr_scratch`]）；验证完再打开
const LEND_SCRATCH: bool = false;
/// 偏移都放得进立即数的帧大小上限（`ldr w` / `str w` 的 12 位按 4 字节缩放，留出余量）
const ADDR_FREE: i64 = 16 * 1024 - 256;
/// 估算用的保存区（被调用者保存寄存器、帧指针、返回地址）
const SAVE_AREA: i64 = 8 * 32;
/// 一个值跨的候选调用不超过这么多个才拆
const SPLIT_MAX_CALLS: usize = 2;

struct Func<'s, 'a, 'i, I: Isa> {
    cx: Cx<'s, 'a>,
    isa: &'i I,
    branches: &'i BranchTable,
    region: RegionId,
    /// 溢出后 `sp` 的值（先用占位值，帧大小定了再建）
    sp1: ValueId,
    /// 槽区已用的字节数
    used: i64,
    /// 返回之前读回返回地址的 op（[`Func::save_return_address`]）
    ra_loads: Vec<OpId>,
    /// 返回地址存放的槽（[`Func::save_return_address`]；调用帧信息用）
    ra_slot: Option<i64>,
    /// 能做尾调用：没有栈上的实参、没有帧对象（没有指向本帧的地址会传给被调函数）
    tail_ok: bool,
    /// 入口存返回地址的 op（[`Func::save_return_address`]）
    ra_store: Option<OpId>,
    /// 入口参数拷贝里可以提示定义在参数寄存器的（不跨调用；[`Func::unify_entry_args`]）
    entry_hints: BTreeSet<ValueId>,
}

impl<'s, 'a, 'i, I: Isa> Func<'s, 'a, 'i, I> {
    fn new(ssa: &'s mut SsaCfg<'a>, dialects: &'s Dialects, region: RegionId, isa: &'i I, branches: &'i BranchTable) -> Self {
        let regs = isa.regs(false);
        let sp1 = ssa.forward(phys(isa, &regs, RegClass::Int, regs.sp));
        Self { cx: Cx { ssa, dialects }, isa, branches, region, sp1, used: 0, ra_loads: Vec::new(), ra_slot: None, tail_ok: false, ra_store: None, entry_hints: BTreeSet::new() }
    }

    fn ssa(&self) -> &SsaCfg<'a> {
        self.cx.ssa
    }

    fn run(mut self, algorithm: Algorithm) -> Result<(), String> {
        self.drop_unreachable();
        self.uniform_args();
        if PARAM_DEDUP {
            self.dedup_params();
        }
        if IV_REBASE {
            self.iv_rebase();
        }
        if EDGE_ARG_SINK {
            self.sink_edge_args();
        }
        if super::regalloc_prog::ENTRY_ARG_UNIFY {
            self.unify_entry_args();
        }
        if SPLIT_CALLS {
            self.split_around_calls();
        }
        let regs = self.isa.regs(false);
        let entry = self.ssa().region(self.region).blocks()[0];
        let sp_in = self.live_in(&regs, entry, RegClass::Int, regs.sp);
        self.outgoing_args(sp_in)?;
        self.isa.prepare(&mut self.cx, self.region);
        let no_stack_args = self.used == 0;
        let frame = self.frame_extent(sp_in)?;
        self.tail_ok = no_stack_args && frame == 0;
        // 帧对象、栈上传进来的实参经帧指针访问（先用占位值，序言里定义）
        let fp = self.ssa().value(sp_in).has_uses().then(|| {
            let fp = self.cx.ssa.forward(phys(self.isa, &regs, RegClass::Int, regs.fp));
            self.cx.ssa.value_mut(sp_in).replace_all_uses(fp);
            fp
        });
        if let Some(fp) = fp {
            self.remat_frame_addrs(fp);
        }
        self.remat_offsets(fp);
        self.remat();
        self.save_return_address(&regs, entry);
        self.split_edges()?;
        let mut regs = self.isa.regs_in(self.ssa(), self.region, fp.is_none());
        let lend = if LEND_SCRATCH { self.isa.addr_scratch() } else { None };
        if let Some(n) = lend {
            regs.lend(n);
        }
        let mut prog = Prog::new(self.ssa(), self.region, self.isa, &regs, self.branches, &self.entry_hints)?;
        let opts = RegallocOptions { verbose_log: false, validate_ssa: cfg!(debug_assertions), algorithm };
        let mut out = regalloc2::run(&prog, &regs.env(), &opts).map_err(|e| format!("regalloc2：{e:?}"))?;
        // 借出了现算地址的寄存器、帧却大到偏移可能放不进立即数（溢出区 + 保存区 + 帧对象，按 4 字节缩放的 12 位估）：收回重分配
        if lend.is_some() && self.used + 8 * out.num_spillslots as i64 + SAVE_AREA + frame >= ADDR_FREE {
            regs = self.isa.regs_in(self.ssa(), self.region, fp.is_none());
            prog = Prog::new(self.ssa(), self.region, self.isa, &regs, self.branches, &self.entry_hints)?;
            out = regalloc2::run(&prog, &regs.env(), &opts).map_err(|e| format!("regalloc2：{e:?}"))?;
        }
        // 有多个单位的类（aarch64 的浮点 / SIMD，16 字节）溢出进栈时溢出区按 16 字节对齐：regalloc2 把这种槽对齐到它的单位数，
        // 区的起点也对齐，`str q` / `ldr q` 才能直接以 sp 为基址（否则偏移不是 16 的倍数，先算地址），分配后删多余存回也认得
        let wide_spill = out.edits.iter().any(|(_, e)| {
            let regalloc2::Edit::Move { from, to } = e;
            let wide = |a: &regalloc2::Allocation| a.as_reg().is_some_and(|r| self.isa.slot_units(r.class()) > 1);
            (from.is_stack() && wide(to)) || (to.is_stack() && wide(from))
        });
        if wide_spill {
            self.used = (self.used + 15) / 16 * 16;
        }
        let slots = self.used;
        self.used += 8 * out.num_spillslots as i64;
        let in_regs = self.spill_regs(&prog, &out, &regs)?;
        let mut saved = self.rewrite(&prog, &out, &regs, slots, &in_regs)?;
        if let Some(class) = self.isa.spill_class() {
            saved.extend(in_regs.values().filter(|&&n| regs.is_callee(class, n)).map(|&n| (class, n)));
        }
        // 先挑"丢弃"：跳转实参也算使用，删实参之后就看不出来了
        self.sink(&prog, &regs);
        self.drop_args(&prog)?;
        self.drop_self_copies();
        self.drop_ra_save(&regs, entry);

        // 帧：溢出槽 + 被调用者保存寄存器 + 调用方的帧指针 + 帧对象
        let mut saves: Vec<(RegClass, u8, i64)> = Vec::new();
        for (class, n) in saved {
            saves.push((class, n, self.new_slot()));
        }
        // 调用时 sp 须 16 字节对齐；进入时已压了 `pushed` 字节（不调用、也没有帧内容时不动 sp）
        let pushed = self.isa.entry_pushed();
        let calls = self.ops().into_iter().any(|o| self.isa.roles().is_call(self.ssa(), o));
        // 叶子函数的帧对象改经 sp 访问、不建帧记录（同 LLVM 的 frame-pointer=non-leaf）：帧指针的每个使用都能改成
        // `sp + 偏移 + 帧大小` 时才改（先按没有帧指针槽算帧大小，只查不改，全都能改再改）
        let n0 = (self.used + frame + pushed + 15) / 16 * 16 - pushed;
        let rebase = REBASE_FRAME && !calls && fp.is_some_and(|fp| {
            let n = n0;
            let uses: Vec<OpId> = self.ssa().value(fp).uses().iter().map(|u| u.op).collect();
            !uses.is_empty() && uses.iter().all(|&o| self.isa.rebase(&mut self.cx, o, fp, self.sp1, n, false))
        });
        let fp_slot = fp.filter(|_| !rebase).map(|_| self.new_slot());
        let n = if pushed != 0 && self.used + frame == 0 && !calls { 0 } else { (self.used + frame + pushed + 15) / 16 * 16 - pushed };
        let mut c = Cursor { at: At::Start(entry) };
        if n == 0 {
            self.cx.ssa.value_mut(self.sp1).define(sp_in);
            self.sp1 = sp_in;
        } else {
            let sp1 = self.isa.add_const(&mut self.cx, &mut c, sp_in, -n, regs.sp);
            self.cx.ssa.value_mut(self.sp1).define(sp1);
            self.sp1 = sp1;
            // 相邻两个槽的通用寄存器成对存（aarch64 的 `stp`）
            let mut i = 0;
            while i < saves.len() {
                let (class, r, slot) = saves[i];
                let v = self.live_in(&regs, entry, class, r);
                match saves.get(i + 1) {
                    Some(&(RegClass::Int, r2, slot2)) if class == RegClass::Int && slot2 == slot + 8 => {
                        let v2 = self.live_in(&regs, entry, RegClass::Int, r2);
                        self.isa.store_pair(&mut self.cx, &mut c, v, v2, sp1, slot);
                        i += 2;
                    }
                    _ => {
                        self.isa.store(&mut self.cx, &mut c, v, sp1, slot);
                        i += 1;
                    }
                }
            }
            if let (Some(fp), Some(slot)) = (fp, fp_slot) {
                let fp_in = self.live_in(&regs, entry, RegClass::Int, regs.fp);
                self.isa.store(&mut self.cx, &mut c, fp_in, sp1, slot);
                let new = self.isa.add_const(&mut self.cx, &mut c, sp1, n, regs.fp);
                self.cx.ssa.value_mut(fp).define(new);
            }
            // 帧指针的使用改成相对序言之后的 sp（帧指针 = sp + 帧大小）
            if rebase && let Some(fp) = fp {
                let uses: Vec<OpId> = self.ssa().value(fp).uses().iter().map(|u| u.op).collect();
                for o in uses {
                    let done = self.isa.rebase(&mut self.cx, o, fp, sp1, n, true);
                    debug_assert!(done, "检查过能改");
                }
            }
            // 调用帧信息（序言之后）：CFA = 序言之后的 sp + 帧大小 + 进入时已压的字节；各寄存器存放处相对 CFA
            let cfa = n + pushed;
            let mut at: Vec<(RegClass, u8, i64)> = saves.iter().map(|&(class, r, slot)| (class, r, slot - cfa)).collect();
            at.extend(fp_slot.map(|slot| (RegClass::Int, regs.fp, slot - cfa)));
            at.extend(regs.lr.zip(self.ra_slot).map(|(lr, slot)| (RegClass::Int, lr, slot - cfa)));
            self.isa.frame_info(&mut self.cx, &mut c, cfa, &at);
        }
        // 先删两端同一寄存器的拷贝：调用结果拷出再拷回返回寄存器（`bl; x0 ← x0; ret`）删掉后调用才紧挨着返回，认得出尾调用
        self.drop_self_copies();
        self.ret_fixups(&regs, n, &saves, fp_slot);
        if COLD_EDGE_TO_END {
            self.sink_cold_edges();
        }
        if EDGE_COPY_SINK {
            self.sink_edge_copies();
        }
        self.thread_jumps();
        if TAIL_DUP_RET {
            self.tail_dup_ret();
        }
        Ok(())
    }

    /// 各自然循环的（头，块）：回边 b → h，h 支配 b；循环体为不经 h 能走到 b 的块与 h
    fn natural_loops(&self, blocks: &[BlockId]) -> Vec<(BlockId, BTreeSet<BlockId>)> {
        let index: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(k, &b)| (b, k)).collect();
        let succ = |b: BlockId| -> Vec<usize> { self.ssa().block(b).ops().last().map(|t| self.ssa().op(t).successors().iter().filter_map(|s| index.get(s).copied()).collect()).unwrap_or_default() };
        let sv: Vec<Vec<usize>> = blocks.iter().map(|&b| succ(b)).collect();
        let mut preds: Vec<Vec<usize>> = vec![Vec::new(); blocks.len()];
        for (b, ss) in sv.iter().enumerate() {
            for &s in ss {
                preds[s].push(b);
            }
        }
        let dom = Dominators::new(&sv);
        let dominates = |a: usize, mut b: usize| -> bool {
            loop {
                if a == b {
                    return true;
                }
                match dom.idom[b] {
                    Some(p) if p != b => b = p,
                    _ => return false,
                }
            }
        };
        let mut loops = Vec::new();
        for (b, ss) in sv.iter().enumerate() {
            for &h in ss {
                if dom.idom[b].is_none() || !dominates(h, b) {
                    continue;
                }
                let mut body: BTreeSet<usize> = BTreeSet::from([h]);
                let mut work = vec![b];
                while let Some(x) = work.pop() {
                    if body.insert(x) {
                        work.extend(preds[x].iter().copied());
                    }
                }
                loops.push((blocks[h], body.into_iter().map(|k| blocks[k]).collect()));
            }
        }
        loops
    }

    /// 分配后的冷边块外移（同 LLVM MachineBlockPlacement 把只拷贝再跳走的冷边块移出热链）：条件跳转落空到一个只有它一个前驱、
    /// 不止一条 op、以无条件跳转结尾的边块（拆边放的拷贝），而跳转目标正是边块之后的块（热路径每次都跳过它）时，若边块那一侧冷——
    /// 分支权重说它少走，或条件跳转在循环里、边块跳出循环而另一侧留在循环里——就条件取反（跳到边块、落空到之后的块），边块挪到函数末尾
    fn sink_cold_edges(&mut self) {
        let roles = self.isa.roles();
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        let n = blocks.len();
        if n < 3 {
            return;
        }
        let loops: Vec<(BlockId, BTreeSet<BlockId>)> = self.natural_loops(&blocks);
        // 单前驱、无条件跳走的边块（拆边放的拷贝与搬运）
        let edge_blocks: BTreeSet<BlockId> = blocks
            .iter()
            .copied()
            .filter(|&b| {
                let ops: Vec<OpId> = self.ssa().block(b).ops().collect();
                self.ssa().block(b).preds().len() == 1 && ops.last().is_some_and(|&j| roles.fall(self.ssa(), j).is_none() && self.ssa().op(j).successors().len() == 1)
            })
            .collect();
        let mut moved: Vec<BlockId> = Vec::new();
        for k in 0..n - 2 {
            let (x, e, next) = (blocks[k], blocks[k + 1], blocks[k + 2]);
            if moved.contains(&x) || moved.contains(&e) {
                continue;
            }
            let Some(t) = self.ssa().block(x).ops().last() else { continue };
            // 条件跳转：后继 0 跳转目标、1 落空
            if roles.fall(self.ssa(), t) != Some(1) || self.ssa().op(t).successors() != [next, e] {
                continue;
            }
            // 边块：只有这一个前驱、不止一条 op、无条件跳走（不落空）
            let eops: Vec<OpId> = self.ssa().block(e).ops().collect();
            let Some(&j) = eops.last() else { continue };
            if eops.len() < 2 || self.ssa().block(e).preds().len() != 1 || roles.fall(self.ssa(), j).is_some() {
                continue;
            }
            let [dest] = self.ssa().op(j).successors()[..] else { continue };
            // 边块那一侧冷
            let w = self.ssa().op(t).attrs().iter().find(|a| &*a.name == crate::behaviors::WEIGHTS).and_then(|a| a.value.as_ref()?.dense_values());
            // 错误汇合块：不是循环头，许多条（≥ 4）边经只拷贝的边块汇到这里
            let sink = !loops.iter().any(|(h, _)| *h == dest) && self.ssa().block(dest).preds().iter().filter(|u| self.ssa().op(u.op).parent_block().is_some_and(|b| edge_blocks.contains(&b))).count() >= 4;
            let cold = match w.as_deref() {
                Some(&[taken, fall]) => fall.saturating_mul(16) <= taken,
                _ => loops.iter().any(|(_, l)| l.contains(&x) && l.contains(&next) && !l.contains(&dest)) || sink,
            };
            if !cold || !roles.invert(&mut self.cx.ssa, t) {
                continue;
            }
            moved.push(e);
        }
        if moved.is_empty() {
            return;
        }
        let mut order: Vec<BlockId> = blocks.iter().copied().filter(|b| !moved.contains(b)).collect();
        order.extend(moved);
        self.cx.ssa.region_mut(self.region).reorder(order);
    }

    /// 分配后回边上的拷贝块并进前驱：条件跳转跳到（不是落空到）一个只有它一个前驱、只有拷贝再无条件跳回之前的块（循环头）的边块时，
    /// 拷贝的目标寄存器都不活进条件跳转的另一个后继、条件跳转也不读它们，就把拷贝挪到条件跳转之前、条件跳转直接跳回循环头、边块删掉：
    /// 每圈少一次跳转，出循环那次多做几条拷贝（同 LLVM 把回边的 PHI 拷贝放在循环体末尾）
    fn sink_edge_copies(&mut self) {
        let roles = self.isa.roles();
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        let at = |x: BlockId| blocks.iter().position(|&y| y == x);
        let reg = |v: ValueId| self.isa.reg_of(&self.ssa().value(v).ty()).and_then(|(c, n)| Some((c, n?)));
        // 真的回边：去向是包含前驱的自然循环的头（排在前面的块不一定是循环头）
        let loops = self.natural_loops(&blocks);
        let back = |x: BlockId, dest: BlockId| loops.iter().any(|(h, l)| *h == dest && l.contains(&x));
        let mut done: Vec<(Vec<OpId>, OpId, usize, BlockId, BlockId)> = Vec::new();
        for &e in &blocks[1..] {
            let [u] = self.ssa().block(e).preds()[..] else { continue };
            let (t, i) = (u.op, u.index as usize);
            let Some(x) = self.ssa().op(t).parent_block() else { continue };
            let ops: Vec<OpId> = self.ssa().block(e).ops().collect();
            let Some((&j, copies)) = ops.split_last() else { continue };
            let [dest] = self.ssa().op(j).successors()[..] else { continue };
            if copies.is_empty() || x == e || roles.fall(self.ssa(), t) == Some(i) || roles.fall(self.ssa(), j).is_some() || !self.ssa().op(j).operands().is_empty() || !at(dest).zip(at(x)).is_some_and(|(d, p)| d <= p) || !back(x, dest) {
                continue;
            }
            let others: Vec<BlockId> = self.ssa().op(t).successors().iter().enumerate().filter(|&(k, _)| k != i).map(|(_, &b)| b).collect();
            let read: BTreeSet<(RegClass, u8)> = self.ssa().op(t).operands().iter().filter_map(|&v| reg(v)).collect();
            let mut dsts = Vec::new();
            let ok = copies.iter().all(|&c| {
                let r = (roles.copy_src(self.ssa(), c).is_some() && self.ssa().op(c).results().len() == 1).then(|| reg(self.ssa().op(c).result(0))).flatten();
                r.is_some_and(|r| {
                    dsts.push(r);
                    !read.contains(&r)
                })
            });
            if !ok || others.iter().any(|&f| dsts.iter().any(|&r| self.reg_live_in(f, r))) {
                continue;
            }
            done.push((copies.to_vec(), t, i, dest, e));
        }
        for (copies, t, i, dest, e) in done {
            for c in copies {
                self.cx.ssa.op_mut(c).move_to(mlirformat::At::Before(t));
            }
            self.cx.ssa.op_mut(t).set_successor(i, dest);
            self.cx.ssa.block_mut(e).erase();
        }
    }

    /// 物理寄存器 `r` 活进块 `b`：分配到 `r` 的某个值在 `b` 入口活着
    fn reg_live_in(&self, b: BlockId, r: (RegClass, u8)) -> bool {
        let reg = |v: ValueId| self.isa.reg_of(&self.ssa().value(v).ty()).and_then(|(c, n)| Some((c, n?)));
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        let mut vals: Vec<ValueId> = self.ssa().region(self.region).blocks().first().map(|&e| self.ssa().block(e).args().to_vec()).unwrap_or_default();
        for &x in &blocks {
            for o in self.ssa().block(x).ops() {
                vals.extend(self.ssa().op(o).results().iter().copied());
            }
        }
        vals.into_iter().filter(|&v| reg(v) == Some(r)).any(|v| self.live_in_blocks(v).contains(&b))
    }

    /// 值 `v` 活进哪些块（同 [`Func::live_out`]：从各用处沿前驱往回走到定义所在的块）
    fn live_in_blocks(&self, v: ValueId) -> BTreeSet<BlockId> {
        let def_block = match self.ssa().value(v).def() {
            mlirformat::Def::Result(o, _) => self.ssa().op(o).parent_block(),
            mlirformat::Def::Arg(b, _) => Some(b),
            mlirformat::Def::Forward => None,
        };
        let mut live_in: BTreeSet<BlockId> = BTreeSet::new();
        let mut work: Vec<BlockId> = Vec::new();
        for u in self.ssa().value(v).uses() {
            if let Some(b) = self.ssa().op(u.op).parent_block()
                && Some(b) != def_block
                && live_in.insert(b)
            {
                work.push(b);
            }
        }
        while let Some(b) = work.pop() {
            for p in self.ssa().block(b).preds() {
                let Some(pb) = self.ssa().op(p.op).parent_block() else { continue };
                if Some(pb) != def_block && live_in.insert(pb) {
                    work.push(pb);
                }
            }
        }
        live_in
    }

    /// 分配前把只作跳转实参的简单定义（加减立即数、拷贝、常量）挪到终结符之前：调度常把它放在对应块参数最后一次使用之前
    /// （如循环里 `p' = p + 8` 先算、`str [p]` 后用），两者活跃区间重叠，regalloc2 合并不了块参数与实参，回边上多一块拷贝。
    /// 挪到块参数最后一次使用之后，两者就能分到同一个寄存器（SSA 里挪后不改语义）
    fn sink_edge_args(&mut self) {
        let roles = self.isa.roles();
        for b in self.ssa().region(self.region).blocks().to_vec() {
            let ops: Vec<OpId> = self.ssa().block(b).ops().collect();
            let Some(&t) = ops.last() else { continue };
            let succs = self.ssa().op(t).successors().to_vec();
            for (k, &to) in succs.iter().enumerate() {
                let Some(args) = self.branches.operands(self.ssa(), t, k) else { continue };
                for (i, &v) in args.iter().enumerate() {
                    let Some(&p) = self.ssa().block(to).args().get(i) else { continue };
                    let Some(d) = self.ssa().value(v).defining_op() else { continue };
                    let Some(at) = ops.iter().position(|&o| o == d) else { continue };
                    // 简单定义、只给终结符用
                    let simple = roles.adds_const(self.ssa(), d) || roles.copy_src(self.ssa(), d).is_some() || roles.remat(self.ssa(), d);
                    if !simple || self.ssa().op(d).results().len() != 1 || !self.ssa().value(v).uses().iter().all(|u| u.op == t) {
                        continue;
                    }
                    // 块参数在本块里、定义之后还用到（去向是本块自己时才看得到；别的块的块参数在本块里没有用处）
                    let later = ops[at + 1..ops.len() - 1].iter().any(|&o| self.ssa().op(o).operands().contains(&p));
                    if !later {
                        continue;
                    }
                    self.cx.ssa.op_mut(d).move_to(At::Before(t));
                }
            }
        }
    }

    /// 入口块把参数（定死寄存器的入口块参数）拷进虚拟寄存器时，参数在别处的用处（operand 寄存器可任意换的 op）改用拷贝：
    /// 否则参数的每个用处都是"这里必须在那个寄存器"的约束，分配器只好把参数留在原寄存器、拷贝另放一个，入口多一条拷贝
    /// （[`regalloc_prog::ENTRY_ARG_UNIFY`]；拷贝的定义另由 def_hints 提示在参数的寄存器）
    fn unify_entry_args(&mut self) {
        let roles = self.isa.roles();
        let Some(&entry) = self.ssa().region(self.region).blocks().first() else { return };
        for c in self.ssa().block(entry).ops().collect::<Vec<_>>() {
            let Some(s) = roles.copy_src(self.ssa(), c) else { continue };
            let [r] = self.ssa().op(c).results() else { continue };
            let r = *r;
            if !matches!(self.ssa().value(s).def(), mlirformat::Def::Arg(b, _) if b == entry) {
                continue;
            }
            let (Some((_, Some(_))), Some((_, None))) = (self.isa.reg_of(self.ssa().value(s).ty()), self.isa.reg_of(self.ssa().value(r).ty())) else { continue };
            if !super::machine::same_kind(self.ssa().value(s).ty(), self.ssa().value(r).ty()) {
                continue;
            }
            // 拷贝跨调用活着时不动：提示定义在参数的寄存器（调用者保存）会让它在调用处被拆开、溢出，不如原样拷进别的寄存器
            if self.crosses_call(r) || self.crosses_call(s) {
                continue;
            }
            // 入口块里拷贝之前的用处不动（拷贝还没定义）
            self.entry_hints.insert(r);
            let before: BTreeSet<OpId> = self.ssa().block(entry).ops().take_while(|&o| o != c).collect();
            let users: Vec<(OpId, usize)> = self.ssa().value(s).uses().iter().map(|u| (u.op, u.index as usize)).collect();
            for (o, i) in users {
                if o != c && !before.contains(&o) && roles.plain_operands(self.ssa(), o) {
                    self.cx.ssa.op_mut(o).set_operand(i, r);
                }
            }
        }
    }

    /// 值 `v` 跨某个调用活着：调用之后在同一块里还用到，或调用所在块里它活出块（且调用在定义之后）
    fn crosses_call(&self, v: ValueId) -> bool {
        let roles = self.isa.roles();
        let out = self.live_out(v);
        let def = self.ssa().value(v).defining_op();
        let uses: BTreeSet<OpId> = self.ssa().value(v).uses().iter().map(|u| u.op).collect();
        for b in self.ssa().region(self.region).blocks().to_vec() {
            let ops: Vec<OpId> = self.ssa().block(b).ops().collect();
            // 块里 `v` 活着的起点：定义之后（定义在本块）或块头（活进本块）
            let start = def.and_then(|d| ops.iter().position(|&o| o == d)).map_or(0, |k| k + 1);
            for (i, &o) in ops.iter().enumerate().skip(start) {
                if !roles.is_call(self.ssa(), o) {
                    continue;
                }
                if out.contains(&b) || ops[i + 1..].iter().any(|x| uses.contains(x)) {
                    // 活进本块或在本块定义才算（不活的块里调用无关）
                    let live_here = start > 0 || self.live_in_blocks(v).contains(&b);
                    if live_here {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 分配后把小的返回块复制进以无条件跳转到它的前驱（同 LLVM TailDuplication 对返回块）：返回块只有不超过两条拷贝和返回时，
    /// 前驱末尾的 `b` 换成这几条，省一次跳转；返回块没有前驱了就删掉
    fn tail_dup_ret(&mut self) {
        let roles = self.isa.roles();
        let entry = self.ssa().region(self.region).blocks()[0];
        for r in self.ssa().region(self.region).blocks().to_vec() {
            let ops: Vec<OpId> = self.ssa().block(r).ops().collect();
            let Some((&ret, body)) = ops.split_last() else { continue };
            if r == entry || !roles.is_ret(self.ssa(), ret) || body.len() > 2 || !body.iter().all(|&o| roles.copy_src(self.ssa(), o).is_some()) {
                continue;
            }
            let preds = self.ssa().block(r).preds().to_vec();
            for u in preds {
                let j = u.op;
                if roles.fall(self.ssa(), j).is_some() || self.ssa().op(j).successors().len() != 1 || !self.ssa().op(j).operands().is_empty() {
                    continue;
                }
                let mut map = Mapping::new();
                for &o in &ops {
                    let c = self.cx.ssa.op_mut(o).clone_op(&mut map);
                    self.cx.ssa.op_mut(c).insert(At::Before(j));
                }
                self.cx.ssa.op_mut(j).erase();
            }
            if self.ssa().block(r).preds().is_empty() {
                self.cx.ssa.block_mut(r).erase();
            }
        }
    }

    /// 只有一条无条件跳转的块（拆边后没有搬运的，如循环回边）：不经落空到它的前驱直接跳到它的目标，没人再到它就删掉
    fn thread_jumps(&mut self) {
        let roles = self.isa.roles();
        let entry = self.ssa().region(self.region).blocks()[0];
        for b in self.ssa().region(self.region).blocks().to_vec() {
            let ops: Vec<OpId> = self.ssa().block(b).ops().collect();
            let [j] = ops[..] else { continue };
            let jump = self.ssa().op(j);
            let [to] = jump.successors()[..] else { continue };
            if b == entry || to == b || !jump.operands().is_empty() || roles.fall(self.ssa(), j).is_some() {
                continue;
            }
            let mut kept = false;
            let preds = self.ssa().block(b).preds().to_vec();
            for &u in &preds {
                let t = u.op;
                let i = u.index as usize;
                if roles.fall(self.ssa(), t) == Some(i) {
                    // 条件跳转跳到本块之后的块、落空到只有一条 `j` 的本块：条件取反，跳到 `j` 的目标，落空到后面那块，本块删掉
                    let blocks = self.ssa().region(self.region).blocks();
                    let next = blocks.iter().position(|&x| x == b).and_then(|k| blocks.get(k + 1)).copied();
                    let taken = self.ssa().op(t).successors().get(1 - i).copied();
                    // 回边：`j` 的目标不在前驱块之后
                    let at = |x: BlockId| blocks.iter().position(|&y| y == x);
                    let back = self.ssa().op(t).parent_block().and_then(at).zip(at(to)).is_some_and(|(p, q)| q <= p);
                    if preds.len() == 1 && i == 1 && next.is_some() && taken == next && roles.invert(&mut self.cx.ssa, t) {
                        self.cx.ssa.op_mut(t).set_successor(0, to);
                        continue;
                    }
                    // 回边（如循环体末尾 `b.eq 出口; b 循环头`）：条件取反直接跳回循环头，本块改成跳出口。每圈少一次跳转，
                    // 只有出循环那一次多走一条 `b`（同 LLVM 把回边放在条件跳转上）
                    if preds.len() == 1 && i == 1 && back && let Some(exit) = taken && roles.invert(&mut self.cx.ssa, t) {
                        self.cx.ssa.op_mut(t).set_successor(0, to);
                        self.cx.ssa.op_mut(t).set_successor(1, b);
                        self.cx.ssa.op_mut(j).set_successor(0, exit);
                        kept = true;
                        continue;
                    }
                    kept = true;
                } else {
                    self.cx.ssa.op_mut(t).set_successor(i, to);
                }
            }
            if !kept {
                self.cx.ssa.block_mut(b).erase();
            }
        }
    }

    /// 分配之后：调用全都紧挨着返回、都能改成尾调用（同 LLVM 的 sibling call）时，返回地址寄存器从没被改写，入口存、返回前读回
    /// 返回地址都删掉，返回直接读入口的返回地址寄存器；它的槽在槽区最末（之后没有溢出槽）时一并收回，常常整个栈帧都不用建。
    /// 分配前照常存（返回地址不跨调用活着），分配后看准了才删，有一处做不成尾调用就保留
    fn drop_ra_save(&mut self, regs: &RegFile, entry: BlockId) {
        let (Some(lr), Some(slot), Some(store)) = (regs.lr, self.ra_slot, self.ra_store) else { return };
        let roles = self.isa.roles();
        let ops = self.ops();
        let rets: Vec<OpId> = ops.iter().copied().filter(|&o| roles.is_ret(self.ssa(), o)).collect();
        let calls: Vec<OpId> = ops.iter().copied().filter(|&o| roles.is_call(self.ssa(), o)).collect();
        let tails: Vec<Option<OpId>> = rets.iter().map(|&r| self.tail_call_of(r).filter(|&c| self.isa.can_tail_call(self.ssa(), c))).collect();
        if rets.is_empty() || tails.iter().any(Option::is_none) || !calls.iter().all(|c| tails.contains(&Some(*c))) {
            return;
        }
        // 返回地址存进栈后 x30 是可分配的：分配器把别的值放进过 x30（调用写的、返回前读回的不算，它们之后删掉）就得保留存取
        let writes_lr = ops.iter().any(|&o| !calls.contains(&o) && !self.ra_loads.contains(&o) && self.ssa().op(o).results().iter().any(|&v| self.isa.reg_of(self.ssa().value(v).ty()) == Some((RegClass::Int, Some(lr)))));
        if writes_lr {
            return;
        }
        let ra = self.live_in(regs, entry, RegClass::Int, lr);
        for &r in &rets {
            self.cx.ssa.op_mut(r).set_operand(0, ra);
        }
        for l in core::mem::take(&mut self.ra_loads) {
            self.cx.ssa.op_mut(l).erase();
        }
        self.cx.ssa.op_mut(store).erase();
        self.ra_slot = None;
        self.ra_store = None;
        if slot + 8 == self.used {
            self.used -= 8;
        }
    }

    /// 返回前：返回地址拷进返回地址寄存器（它可能在要恢复的寄存器里），恢复被调用者保存寄存器、帧指针、sp（帧大小 `n`）
    fn ret_fixups(&mut self, regs: &RegFile, n: i64, saves: &[(RegClass, u8, i64)], fp_slot: Option<i64>) {
        let sp1 = self.sp1;
        let roles = self.isa.roles();
        let rets: Vec<OpId> = self.ops().into_iter().filter(|&o| roles.is_ret(self.ssa(), o)).collect();
        for r in rets {
            // 尾调用只在有返回地址寄存器的目标上认（x86 的返回没有返回地址 operand，void 函数的 ret 一个 operand 都没有）
            let tail = regs.lr.and_then(|_| self.tail_call_of(r));
            let mut c = Cursor { at: At::Before(r) };
            if let Some(lr_reg) = regs.lr {
                let target = self.ssa().op(r).operand(0);
                if self.isa.reg_of(self.ssa().value(target).ty()) != Some((RegClass::Int, Some(lr_reg))) {
                    let lr = self.isa.mv(&mut self.cx, &mut c, target, lr_reg);
                    self.cx.ssa.op_mut(r).set_operand(0, lr);
                }
            }
            let mut i = 0;
            while i < saves.len() {
                let (class, reg, slot) = saves[i];
                let ty = phys(self.isa, regs, class, reg);
                match saves.get(i + 1) {
                    Some(&(RegClass::Int, r2, slot2)) if class == RegClass::Int && slot2 == slot + 8 => {
                        self.isa.load_pair(&mut self.cx, &mut c, &ty, sp1, slot, reg, r2);
                        i += 2;
                    }
                    _ => {
                        self.isa.load(&mut self.cx, &mut c, &ty, sp1, slot, reg);
                        i += 1;
                    }
                }
            }
            if let Some(slot) = fp_slot {
                let ty = phys(self.isa, regs, RegClass::Int, regs.fp);
                self.isa.load(&mut self.cx, &mut c, &ty, sp1, slot, regs.fp);
            }
            if n != 0 {
                self.isa.add_const(&mut self.cx, &mut c, sp1, n, regs.sp);
            }
            // 尾调用：栈帧拆完之后跳到被调函数，删掉调用与返回
            // 返回地址取 `r` 此刻的第 0 个 operand（读回的或拷回的），跳转隐式读它，免得被当作没人用的拷贝删掉
            if let Some(call) = tail
                && let ra = self.ssa().op(r).operand(0)
                && self.isa.tail_call(&mut self.cx, &mut c, call, Some(ra))
            {
                self.cx.ssa.op_mut(r).erase();
                self.cx.ssa.op_mut(call).erase();
            }
        }
    }

    /// 返回 `r` 能改成尾调用（同 LLVM 的 sibling call）：本函数没有栈上实参与帧对象，`r` 前面紧挨着一个调用（中间至多是
    /// 读回返回地址的那条），返回的值都是这个调用的结果。给出这个调用
    fn tail_call_of(&self, r: OpId) -> Option<OpId> {
        if !self.tail_ok {
            return None;
        }
        let ssa = self.ssa();
        let mut prev = ssa.op(r).prev()?;
        if self.ra_loads.contains(&prev) {
            prev = ssa.op(prev).prev()?;
        }
        if !self.isa.roles().is_call(ssa, prev) {
            return None;
        }
        // 第 0 个 operand 是返回地址，其余是返回值
        let rets = ssa.op(r).operands().get(1..).unwrap_or(&[]);
        rets.iter().all(|&v| ssa.value(v).defining_op() == Some(prev)).then_some(prev)
    }

    /// 常量重做：只装常量的值（[`MachineOp::remat`]）在调用之后的用处重新装一次，不跨调用活着（否则要占被调用者
    /// 保存的寄存器，序言 / 尾声里存取）。调用之后：块里调用后面，或块的入口能从某个调用走到。
    /// 要两条以上才装得出的常量（`mov` + `movk` 链，如除以常数的魔数）有用处在含调用的循环里时不重做：每圈重做的代价
    /// 比序言 / 尾声里存取一个被调用者保存寄存器大（同 LLVM 按重算代价取舍，留在 x19–x28）
    fn remat(&mut self) {
        let roles = self.isa.roles();
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        // 入口能从调用走到的块
        let mut reached: BTreeSet<BlockId> = BTreeSet::new();
        let mut work: Vec<BlockId> = Vec::new();
        for &b in &blocks {
            if self.ssa().block(b).ops().any(|o| roles.is_call(self.ssa(), o)) {
                work.push(b);
            }
        }
        let mut seen: BTreeSet<BlockId> = BTreeSet::new();
        while let Some(b) = work.pop() {
            if !seen.insert(b) {
                continue;
            }
            if let Some(t) = self.ssa().block(b).ops().last() {
                for &s in self.ssa().op(t).successors() {
                    reached.insert(s);
                    work.push(s);
                }
            }
        }
        // 含调用的循环里的块：与某个调用块互相可达
        let succs = |ssa: &SsaCfg<'_>, b: BlockId| -> Vec<BlockId> { ssa.block(b).ops().last().map(|t| ssa.op(t).successors().to_vec()).unwrap_or_default() };
        let mut preds: BTreeMap<BlockId, Vec<BlockId>> = BTreeMap::new();
        for &b in &blocks {
            for s in succs(self.ssa(), b) {
                preds.entry(s).or_default().push(b);
            }
        }
        let mut hot: BTreeSet<BlockId> = BTreeSet::new();
        for &c in &blocks {
            if hot.contains(&c) || !self.ssa().block(c).ops().any(|o| roles.is_call(self.ssa(), o)) {
                continue;
            }
            // 从 `c` 出发往后 / 往前能走到的块（起点本身只有绕回来才算）
            let walk = |next: &dyn Fn(BlockId) -> Vec<BlockId>| -> BTreeSet<BlockId> {
                let mut seen = BTreeSet::new();
                let mut work = next(c);
                while let Some(b) = work.pop() {
                    if seen.insert(b) {
                        work.extend(next(b));
                    }
                }
                seen
            };
            let fwd = walk(&|b| succs(self.ssa(), b));
            if !fwd.contains(&c) {
                continue;
            }
            let bwd = walk(&|b| preds.get(&b).cloned().unwrap_or_default());
            hot.extend(fwd.intersection(&bwd).copied());
        }
        // 只装常量、被别的 op 用到的值（链上中间那些只给下一个用，跟着链头走）
        let roots: Vec<OpId> = blocks
            .iter()
            .flat_map(|&b| self.ssa().block(b).ops().collect::<Vec<_>>())
            .filter(|&o| {
                roles.remat(self.ssa(), o) && {
                    let v = self.ssa().op(o).result(0);
                    !self.ssa().value(v).uses().iter().any(|u| roles.remat(self.ssa(), u.op))
                }
            })
            .collect();
        for d in roots {
            let v = self.ssa().op(d).result(0);
            let home = self.ssa().op(d).parent_block();
            // 链（至少两条）且有用处在含调用的循环里：不重做
            if self.ssa().op(d).operands().iter().any(|&x| self.ssa().value(x).defining_op().is_some_and(|p| roles.remat(self.ssa(), p)))
                && self.ssa().value(v).uses().iter().any(|u| self.ssa().op(u.op).parent_block().is_some_and(|b| hot.contains(&b)))
            {
                continue;
            }
            for &b in &blocks {
                let users: BTreeSet<OpId> = self.ssa().value(v).uses().iter().map(|u| u.op).collect();
                if !self.ssa().block(b).ops().any(|o| users.contains(&o)) {
                    continue;
                }
                // 块入口时 `v` 能不能直接用：本块（`d` 之后才有）或从不经过调用
                let mut cur = if Some(b) == home || reached.contains(&b) { None } else { Some(v) };
                for o in self.ssa().block(b).ops().collect::<Vec<_>>() {
                    if o == d {
                        cur = Some(v);
                        continue;
                    }
                    if users.contains(&o) {
                        let now = match cur {
                            Some(x) => x,
                            None => {
                                let x = self.remat_before(d, o);
                                cur = Some(x);
                                x
                            }
                        };
                        if now != v {
                            let operands = self.ssa().op(o).operands().to_vec();
                            for (i, x) in operands.into_iter().enumerate() {
                                if x == v {
                                    self.cx.ssa.op_mut(o).set_operand(i, now);
                                }
                            }
                        }
                    }
                    if roles.is_call(self.ssa(), o) {
                        cur = None;
                    }
                }
            }
            if !self.ssa().value(v).has_uses() {
                self.erase_chain(d);
            }
        }
    }

    /// 有调用的函数：返回地址（进入时的返回地址寄存器）在入口存进自己的栈槽，每个返回之前读回返回地址寄存器
    /// （同 LLVM 序言 / 尾声里存取 `x30` / `ra`）。否则它是一个跨调用活着的值，要占一个被调用者保存寄存器，
    /// 那个寄存器又得在序言 / 尾声里存取，还多两次拷贝
    fn save_return_address(&mut self, regs: &RegFile, entry: BlockId) {
        let Some(lr) = regs.lr else { return };
        let roles = self.isa.roles();
        let ops = self.ops();
        if !ops.iter().any(|&o| roles.is_call(self.ssa(), o)) {
            return;
        }
        let rets: Vec<OpId> = ops.into_iter().filter(|&o| roles.is_ret(self.ssa(), o)).collect();
        let ra = match rets.first() {
            Some(&first) => self.ssa().op(first).operand(0),
            // 不返回的函数（以 `panic_fmt` 之类结尾）：展开时也要从栈上找到返回地址（否则展开器读到的返回地址寄存器是本函数里
            // 调用的返回点，在这一帧上原地转圈），出调用帧信息时照样存，只是不用读回
            None if self.isa.unwind_info() => self.live_in(regs, entry, RegClass::Int, lr),
            None => return,
        };
        if self.isa.reg_of(self.ssa().value(ra).ty()) != Some((RegClass::Int, Some(lr))) || rets.iter().any(|&r| self.ssa().op(r).operand(0) != ra) {
            return;
        }
        let slot = self.new_slot();
        self.ra_slot = Some(slot);
        let sp1 = self.sp1;
        let mut c = Cursor { at: At::Start(entry) };
        self.isa.store(&mut self.cx, &mut c, ra, sp1, slot);
        if let At::After(o) = c.at {
            self.ra_store = Some(o);
        }
        let ty = self.ssa().value(ra).ty().clone();
        for r in rets {
            let mut c = Cursor { at: At::Before(r) };
            let v = self.isa.load(&mut self.cx, &mut c, &ty, sp1, slot, lr);
            self.cx.ssa.op_mut(r).set_operand(0, v);
            if let Some(d) = self.ssa().value(v).defining_op() {
                self.ra_loads.push(d);
            }
        }
    }

    /// 栈上地址重做：`fp + 常量`（[`MachineOp::adds_const`]）在每个用到它的块里、第一个用处前面重算一次，
    /// 不从入口一直活到各处（否则占寄存器、压力大时进溢出槽，每次调用都要先存后取）。帧指针跨调用不变
    fn remat_frame_addrs(&mut self, fp: ValueId) {
        let roles = self.isa.roles();
        let defs: Vec<OpId> = self
            .ssa()
            .value(fp)
            .uses()
            .iter()
            .map(|u| u.op)
            .filter(|&o| roles.adds_const(self.ssa(), o) && self.ssa().op(o).results().len() == 1 && self.ssa().op(o).operands() == [fp])
            .collect();
        for d in defs {
            let v = self.ssa().op(d).result(0);
            let users: BTreeSet<OpId> = self.ssa().value(v).uses().iter().map(|u| u.op).collect();
            if users.len() <= 1 && users.iter().all(|&u| self.ssa().op(u).parent_block() == self.ssa().op(d).parent_block()) {
                continue;
            }
            let blocks = self.ssa().region(self.region).blocks().to_vec();
            for b in blocks {
                let Some(first) = self.ssa().block(b).ops().find(|o| users.contains(o)) else { continue };
                let mut map = Mapping::new();
                let c = self.cx.ssa.op_mut(d).clone_op(&mut map);
                self.cx.ssa.op_mut(c).insert(At::Before(first));
                let nv = self.ssa().op(c).result(0);
                for o in self.ssa().block(b).ops().filter(|o| users.contains(o)).collect::<Vec<_>>() {
                    let operands = self.ssa().op(o).operands().to_vec();
                    for (i, x) in operands.into_iter().enumerate() {
                        if x == v {
                            self.cx.ssa.op_mut(o).set_operand(i, nv);
                        }
                    }
                }
            }
            if !self.ssa().value(v).has_uses() {
                self.cx.ssa.op_mut(d).erase();
            }
        }
    }

    /// 跨调用的 `base + 常量`（[`MachineOp::adds_const`]，帧指针的见 [`Self::remat_frame_addrs`]）在用处重做（同 LLVM 寄存器
    /// 分配的重算：操作数在那里本来就活着才做）：只在调用之后（从调用走得到的块，或块里经过了调用）、`base` 在那一点
    /// 还活着时，在块里第一个用处前算一份。这样它不必占着被调用者保存寄存器（或进溢出槽）跨过调用，`base` 也不多活
    fn remat_offsets(&mut self, fp: Option<ValueId>) {
        let roles = self.isa.roles();
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        let reached = self.after_calls(&blocks);
        let defs: Vec<OpId> = blocks
            .iter()
            .flat_map(|&b| self.ssa().block(b).ops().collect::<Vec<_>>())
            .filter(|&o| {
                let op = self.ssa().op(o);
                roles.adds_const(self.ssa(), o) && op.results().len() == 1 && op.operands().len() == 1 && Some(op.operands()[0]) != fp
            })
            .collect();
        // 不含调用的循环（同一个头的回边合并）：（头，块，唯一进入前驱）
        let mut quiet: Vec<(BTreeSet<BlockId>, Option<BlockId>)> = Vec::new();
        if REMAT_OFF_LOOP {
            let mut by_head: BTreeMap<BlockId, BTreeSet<BlockId>> = BTreeMap::new();
            for (h, l) in self.natural_loops(&blocks) {
                by_head.entry(h).or_default().extend(l);
            }
            for (h, l) in by_head {
                if l.iter().any(|&b| self.ssa().block(b).ops().any(|o| roles.is_call(self.ssa(), o))) {
                    continue;
                }
                let outside: Vec<BlockId> = self.ssa().block(h).preds().iter().filter_map(|u| self.ssa().op(u.op).parent_block()).filter(|p| !l.contains(p)).collect();
                let pre = match outside[..] {
                    [p] if self.ssa().block(p).ops().last().is_some_and(|t| self.ssa().op(t).successors() == [h]) => Some(p),
                    _ => None,
                };
                quiet.push((l, pre));
            }
            // 外层先：一个块取包含它的最大的那个
            quiet.sort_by_key(|(l, _)| core::cmp::Reverse(l.len()));
        }
        for d in defs {
            let v = self.ssa().op(d).result(0);
            let base = self.ssa().op(d).operands()[0];
            let home = self.ssa().op(d).parent_block();
            let users: BTreeSet<OpId> = self.ssa().value(v).uses().iter().map(|u| u.op).collect();
            if users.iter().all(|&u| self.ssa().op(u).parent_block() == home) {
                continue;
            }
            let live_out = self.live_out(base);
            // 不含原定义、不含调用的循环里的用处：在循环的唯一进入前驱末尾重算一份，循环里都读它（同 LLVM 循环外算一次）；
            // 没有唯一进入前驱的循环里不重算（保留原值）
            let mut skip: BTreeSet<BlockId> = BTreeSet::new();
            for (l, pre) in &quiet {
                if home.is_some_and(|h| l.contains(&h)) || l.iter().all(|b| skip.contains(b)) {
                    continue;
                }
                let in_loop: Vec<OpId> = users.iter().copied().filter(|&u| self.ssa().op(u).parent_block().is_some_and(|b| l.contains(&b))).collect();
                if in_loop.is_empty() {
                    continue;
                }
                skip.extend(l.iter().copied());
                let Some(p) = *pre else { continue };
                if !reached.contains(&p) && !self.ssa().block(p).ops().any(|o| roles.is_call(self.ssa(), o)) {
                    continue;
                }
                let Some(t) = self.ssa().block(p).ops().last() else { continue };
                if !live_out.contains(&p) {
                    continue;
                }
                let mut map = Mapping::new();
                let c = self.cx.ssa.op_mut(d).clone_op(&mut map);
                self.cx.ssa.op_mut(c).insert(At::Before(t));
                let x = self.ssa().op(c).result(0);
                for u in in_loop {
                    let operands = self.ssa().op(u).operands().to_vec();
                    for (k, y) in operands.into_iter().enumerate() {
                        if y == v {
                            self.cx.ssa.op_mut(u).set_operand(k, x);
                        }
                    }
                }
            }
            for &b in &blocks {
                if Some(b) == home || skip.contains(&b) || !self.ssa().block(b).ops().any(|o| users.contains(&o)) {
                    continue;
                }
                let ops: Vec<OpId> = self.ssa().block(b).ops().collect();
                // 块入口是否已过调用；当前可用的副本
                let mut crossed = reached.contains(&b);
                let mut cur: Option<ValueId> = None;
                for (i, &o) in ops.iter().enumerate() {
                    if users.contains(&o) && crossed {
                        let now = match cur {
                            Some(x) => x,
                            None => {
                                // `base` 在这一点活着：块里之后还用到，或活出本块
                                let used_later = ops[i..].iter().any(|&p| self.ssa().op(p).operands().contains(&base));
                                if !used_later && !live_out.contains(&b) {
                                    continue;
                                }
                                let mut map = Mapping::new();
                                let c = self.cx.ssa.op_mut(d).clone_op(&mut map);
                                self.cx.ssa.op_mut(c).insert(At::Before(o));
                                let x = self.ssa().op(c).result(0);
                                cur = Some(x);
                                x
                            }
                        };
                        let operands = self.ssa().op(o).operands().to_vec();
                        for (k, x) in operands.into_iter().enumerate() {
                            if x == v {
                                self.cx.ssa.op_mut(o).set_operand(k, now);
                            }
                        }
                    }
                    if roles.is_call(self.ssa(), o) {
                        crossed = true;
                        cur = None;
                    }
                }
            }
            if !self.ssa().value(v).has_uses() {
                self.cx.ssa.op_mut(d).erase();
            }
        }
    }

    /// 从调用走得到的块（块入口时已经过某次调用）
    fn after_calls(&self, blocks: &[BlockId]) -> BTreeSet<BlockId> {
        let roles = self.isa.roles();
        let mut reached: BTreeSet<BlockId> = BTreeSet::new();
        let mut work: Vec<BlockId> = blocks.iter().copied().filter(|&b| self.ssa().block(b).ops().any(|o| roles.is_call(self.ssa(), o))).collect();
        let mut seen: BTreeSet<BlockId> = BTreeSet::new();
        while let Some(b) = work.pop() {
            if !seen.insert(b) {
                continue;
            }
            if let Some(t) = self.ssa().block(b).ops().last() {
                for &s in self.ssa().op(t).successors() {
                    reached.insert(s);
                    work.push(s);
                }
            }
        }
        reached
    }

    /// 值 `v` 活出哪些块（单个变量的活跃分析：从各用处沿前驱往回走到定义所在的块）
    fn live_out(&self, v: ValueId) -> BTreeSet<BlockId> {
        let def_block = match self.ssa().value(v).def() {
            mlirformat::Def::Result(o, _) => self.ssa().op(o).parent_block(),
            mlirformat::Def::Arg(b, _) => Some(b),
            mlirformat::Def::Forward => None,
        };
        let mut live_in: BTreeSet<BlockId> = BTreeSet::new();
        let mut out: BTreeSet<BlockId> = BTreeSet::new();
        let mut work: Vec<BlockId> = Vec::new();
        for u in self.ssa().value(v).uses() {
            if let Some(b) = self.ssa().op(u.op).parent_block()
                && Some(b) != def_block
                && live_in.insert(b)
            {
                work.push(b);
            }
        }
        while let Some(b) = work.pop() {
            for p in self.ssa().block(b).preds() {
                let Some(pb) = self.ssa().op(p.op).parent_block() else { continue };
                out.insert(pb);
                if Some(pb) != def_block && live_in.insert(pb) {
                    work.push(pb);
                }
            }
        }
        out
    }

    /// 在 `at` 前重做 `d` 那条常量链，返回新值
    fn remat_before(&mut self, d: OpId, at: OpId) -> ValueId {
        let mut map = Mapping::new();
        for x in self.ssa().op(d).operands().to_vec() {
            let def = self.ssa().value(x).defining_op().expect("常量链上的 operand 由 op 定义");
            let y = self.remat_before(def, at);
            map.map_value(x, y);
        }
        let c = self.cx.ssa.op_mut(d).clone_op(&mut map);
        self.cx.ssa.op_mut(c).insert(At::Before(at));
        self.ssa().op(c).result(0)
    }

    /// 删掉没人用的常量链 `d`
    fn erase_chain(&mut self, d: OpId) {
        let inputs = self.ssa().op(d).operands().to_vec();
        self.cx.ssa.op_mut(d).erase();
        for x in inputs {
            if !self.ssa().value(x).has_uses()
                && let Some(def) = self.ssa().value(x).defining_op()
            {
                self.erase_chain(def);
            }
        }
    }

    /// 源与目标是同一个物理寄存器的拷贝：使用者改用源，拷贝删掉（sp 的除外）
    fn drop_self_copies(&mut self) {
        let roles = self.isa.roles();
        for o in self.ops() {
            let Some(src) = roles.copy_src(self.ssa(), o) else { continue };
            let dst = self.ssa().op(o).result(0);
            let (Some(a), Some(b)) = (self.isa.reg_of(self.ssa().value(src).ty()), self.isa.reg_of(self.ssa().value(dst).ty())) else { continue };
            if a == b && a.1.is_some() && (a.0, a.1) != (RegClass::Int, Some(self.isa.regs(false).sp)) {
                self.cx.ssa.value_mut(dst).replace_all_uses(src);
                self.cx.ssa.op_mut(o).erase();
            }
        }
    }

    /// 函数里的 op，按块的次序
    fn ops(&self) -> Vec<OpId> {
        let ssa = self.ssa();
        ssa.region(self.region).blocks().iter().flat_map(|&b| ssa.block(b).ops()).collect()
    }

    /// 入口块里物理寄存器 `class`/`n` 的 live-in（没有就添一个入口块参数；同一寄存器有几个时取第一个）
    fn live_in(&mut self, regs: &RegFile, entry: BlockId, class: RegClass, n: u8) -> ValueId {
        if let Some(&v) = self.ssa().block(entry).args().iter().find(|&&v| self.isa.reg_of(self.ssa().value(v).ty()) == Some((class, Some(n)))) {
            return v;
        }
        let ty = phys(self.isa, regs, class, n);
        self.cx.ssa.block_mut(entry).add_arg(ty, None)
    }

    /// 新的 8 字节槽
    fn new_slot(&mut self) -> i64 {
        let s = self.used;
        self.used += 8;
        s
    }

    /// 调用时栈上的实参：选指令用"`sp_in` 拷到 sp"标出"调用时的 sp"，这里换成序言之后的 `sp`，
    /// 并在槽区最下面留出实参区（取各处最大的偏移）
    fn outgoing_args(&mut self, sp_in: ValueId) -> Result<(), String> {
        let roles = self.isa.roles();
        let sp = self.isa.regs(false).sp;
        let ssa = self.ssa();
        let marks: Vec<OpId> = ssa
            .value(sp_in)
            .uses()
            .iter()
            .map(|u| u.op)
            .filter(|&o| roles.copy_src(ssa, o) == Some(sp_in) && self.isa.reg_of(ssa.value(ssa.op(o).result(0)).ty()) == Some((RegClass::Int, Some(sp))))
            .collect();
        let mut size = 0i64;
        for m in marks {
            let r = self.ssa().op(m).result(0);
            for u in self.ssa().value(r).uses() {
                let off = roles.sp_offset(self.ssa(), u.op, r).ok_or_else(|| format!("`{}` 用到调用时的 `sp` 的方式不认识", self.ssa().op(u.op).name()))?;
                size = size.max(off + 8);
            }
            let sp1 = self.sp1;
            self.cx.ssa.value_mut(r).replace_all_uses(sp1);
            self.cx.ssa.op_mut(m).erase();
        }
        self.used = self.used.max((size + 15) / 16 * 16);
        Ok(())
    }

    /// 帧对象占的字节数：`sp_in` 的使用者里最深的负偏移
    fn frame_extent(&self, sp_in: ValueId) -> Result<i64, String> {
        let roles = self.isa.roles();
        let mut deepest = 0i64;
        for u in self.ssa().value(sp_in).uses() {
            let off = roles.sp_offset(self.ssa(), u.op, sp_in).ok_or_else(|| format!("`{}` 用到 `sp` 的方式不认识", self.ssa().op(u.op).name()))?;
            deepest = deepest.min(off);
        }
        Ok(-deepest)
    }

    /// 先删掉入口到不了的块（regalloc2 只从入口块起看块，到不了的块里的值它不认识）
    fn drop_unreachable(&mut self) {
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        let mut seen: BTreeSet<BlockId> = BTreeSet::new();
        let mut stack = alloc::vec![blocks[0]];
        while let Some(b) = stack.pop() {
            if !seen.insert(b) {
                continue;
            }
            if let Some(t) = self.ssa().block(b).ops().last() {
                stack.extend(self.ssa().op(t).successors().iter().copied());
            }
        }
        let dead: Vec<BlockId> = blocks.into_iter().filter(|b| !seen.contains(b)).collect();
        if !dead.is_empty() {
            self.cx.ssa.erase_blocks(&dead);
        }
    }

    /// 每条进来的边都传同一个值（自己传给自己的不算）的块参数换成那个值，各边上的实参删掉（同 LLVM 的平凡 phi 化简）：
    /// 否则每条边上都要一次搬运。只换虚拟寄存器里、类型相同的值（物理寄存器的值不延长它的活跃范围）。SSA 里每条边都传的
    /// 值支配所有前驱，也就支配这个块
    /// 块参数 `p` 沿一条边换成 `v = p + off`（如循环里指针 `p - 4` 传回循环头）时，`p` 在 `v` 定义之后的用处若是（`p` + 立即数），
    /// 改成从 `v` 算（`p - 2` → `v + 2`），`p` 就死在 `v` 的定义处、能和 `v` 分到同一寄存器，回边上不用再拷贝（同 LLVM LSR 把同一归纳变量的
    /// 多个偏移收成一个）。`p` 的所有用处都在 `v` 的定义块里、定义之后的都能改才改
    fn iv_rebase(&mut self) {
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        let mut edges: BTreeMap<BlockId, Vec<(OpId, usize)>> = BTreeMap::new();
        for &b in &blocks {
            let Some(t) = self.ssa().block(b).ops().last() else { continue };
            for (k, &s) in self.ssa().op(t).successors().iter().enumerate() {
                edges.entry(s).or_default().push((t, k));
            }
        }
        for &h in &blocks[1..] {
            let Some(ins) = edges.get(&h) else { continue };
            for i in 0..self.ssa().block(h).args().len() {
                let p = self.ssa().block(h).args()[i];
                for &(t, k) in ins {
                    let Some(v) = self.branches.operands(self.ssa(), t, k).and_then(|xs| xs.get(i).copied()) else { continue };
                    let Some(d) = self.ssa().value(v).defining_op() else { continue };
                    let Some((base, off)) = self.isa.imm_offset(self.ssa(), d) else { continue };
                    let Some(b) = self.ssa().op(d).parent_block() else { continue };
                    if base != p || self.ssa().value(v).ty() != self.ssa().value(p).ty() {
                        continue;
                    }
                    let ops: Vec<OpId> = self.ssa().block(b).ops().collect();
                    let Some(at) = ops.iter().position(|&o| o == d) else { continue };
                    let mut later = Vec::new();
                    let mut ok = true;
                    for u in self.ssa().value(p).uses() {
                        if u.op == d {
                            continue;
                        }
                        match ops.iter().position(|&o| o == u.op) {
                            Some(j) if j < at => {}
                            Some(_) if self.ssa().op(u.op).results().iter().all(|&r| self.ssa().value(r).ty() == self.ssa().value(p).ty()) => later.push(u.op),
                            _ => {
                                ok = false;
                                break;
                            }
                        }
                    }
                    later.dedup();
                    if !ok || later.is_empty() || !later.iter().all(|&u| self.isa.rebase(&mut self.cx, u, p, v, -off, false)) {
                        continue;
                    }
                    for u in later {
                        let done = self.isa.rebase(&mut self.cx, u, p, v, -off, true);
                        debug_assert!(done, "检查过能改");
                    }
                    break;
                }
            }
        }
    }

    /// 分配前合并重复的块参数：每条进边都给块的两个参数传同一个值时，后一个的用处改用前一个、删掉它和各边上的实参
    /// （同一个值在一条边上传给两个参数，两个参数各占一个寄存器，边上多一条拷贝）
    fn dedup_params(&mut self) {
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        let mut edges: BTreeMap<BlockId, Vec<(OpId, usize)>> = BTreeMap::new();
        for &b in &blocks {
            let Some(t) = self.ssa().block(b).ops().last() else { continue };
            for (k, &s) in self.ssa().op(t).successors().iter().enumerate() {
                edges.entry(s).or_default().push((t, k));
            }
        }
        for &b in blocks.iter().skip(1) {
            let Some(ins) = edges.get(&b) else { continue };
            let mut j = self.ssa().block(b).args().len();
            while j > 1 {
                j -= 1;
                let args: Option<Vec<Vec<ValueId>>> = ins.iter().map(|&(t, k)| self.branches.operands(self.ssa(), t, k)).collect();
                let Some(args) = args else { break };
                if args.iter().any(|a| a.len() != self.ssa().block(b).args().len()) {
                    break;
                }
                let pj = self.ssa().block(b).args()[j];
                let ty = self.ssa().value(pj).ty().clone();
                let Some(i) = (0..j).find(|&i| self.ssa().value(self.ssa().block(b).args()[i]).ty() == &ty && args.iter().all(|a| a[i] == a[j])) else { continue };
                let pi = self.ssa().block(b).args()[i];
                for &(t, k) in ins {
                    let Some(mut xs) = self.branches.operands(self.ssa(), t, k) else { continue };
                    xs.remove(j);
                    self.branches.set_operands(self.cx.ssa, t, k, xs);
                }
                self.cx.ssa.value_mut(pj).replace_all_uses(pi);
                self.cx.ssa.block_mut(b).erase_arg(j);
            }
        }
    }

    fn uniform_args(&mut self) {
        loop {
            let blocks = self.ssa().region(self.region).blocks().to_vec();
            // 各块的进边：（前驱的终结符，后继下标）
            let mut edges: BTreeMap<BlockId, Vec<(OpId, usize)>> = BTreeMap::new();
            for &b in &blocks {
                let Some(t) = self.ssa().block(b).ops().last() else { continue };
                for (k, &s) in self.ssa().op(t).successors().iter().enumerate() {
                    edges.entry(s).or_default().push((t, k));
                }
            }
            let mut changed = false;
            for &b in &blocks[1..] {
                let Some(ins) = edges.get(&b) else { continue };
                for i in (0..self.ssa().block(b).args().len()).rev() {
                    let a = self.ssa().block(b).args()[i];
                    let mut only = None;
                    let mut ok = true;
                    for &(t, k) in ins {
                        match self.branches.operands(self.ssa(), t, k).and_then(|xs| xs.get(i).copied()) {
                            Some(v) if v == a => {}
                            Some(v) if only.is_none_or(|o| o == v) => only = Some(v),
                            _ => {
                                ok = false;
                                break;
                            }
                        }
                    }
                    let Some(v) = only.filter(|_| ok) else { continue };
                    let ty = self.ssa().value(v).ty();
                    if ty != self.ssa().value(a).ty() || !self.isa.reg_of(ty).is_some_and(|(_, n)| n.is_none()) {
                        continue;
                    }
                    for &(t, k) in ins {
                        let Some(mut xs) = self.branches.operands(self.ssa(), t, k) else { continue };
                        xs.remove(i);
                        self.branches.set_operands(self.cx.ssa, t, k, xs);
                    }
                    self.cx.ssa.value_mut(a).replace_all_uses(v);
                    self.cx.ssa.block_mut(b).erase_arg(i);
                    changed = true;
                }
            }
            if !changed {
                return;
            }
        }
    }

    /// 冷调用周围拆活跃区间（同 LLVM 在调用处拆分、只在调用前后溢出）：循环里不是每圈都走的调用（所在块不支配循环的某个
    /// 回边源块，如 `Vec` 满了才扩容），跨它活着的虚拟寄存器值在调用前拷一份、调用后换用拷回的值（汇合处补块参数，SSA 重建）。
    /// 否则这些值整段都得放进被调用者保存寄存器，放不下的整段溢出，热路径上也每圈读写栈。每圈都调用的循环不拆（拆了每圈多两次拷贝）
    fn split_around_calls(&mut self) {
        let roles = self.isa.roles();
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        let index: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(k, &b)| (b, k)).collect();
        let succ_of = |ssa: &SsaCfg<'_>, b: BlockId| -> Vec<BlockId> { ssa.block(b).ops().last().map(|t| ssa.op(t).successors().to_vec()).unwrap_or_default() };
        let succs: Vec<Vec<usize>> = blocks.iter().map(|&b| succ_of(self.ssa(), b).iter().filter_map(|s| index.get(s).copied()).collect()).collect();
        let dom = Dominators::new(&succs);
        let dominates = |a: usize, mut b: usize| -> bool {
            loop {
                if a == b {
                    return true;
                }
                match dom.idom[b] {
                    Some(p) if p != b => b = p,
                    _ => return false,
                }
            }
        };
        let mut preds: Vec<Vec<usize>> = vec![Vec::new(); blocks.len()];
        for (b, ss) in succs.iter().enumerate() {
            for &s in ss {
                preds[s].push(b);
            }
        }
        // 自然循环：回边 b → h（h 支配 b）；各循环（头，体，回边源块）
        let mut loops: Vec<(usize, BTreeSet<usize>, Vec<usize>)> = Vec::new();
        for (b, ss) in succs.iter().enumerate() {
            for &h in ss {
                if dom.idom[b].is_none() || !dominates(h, b) {
                    continue;
                }
                let mut body = BTreeSet::from([h]);
                let mut work = alloc::vec![b];
                while let Some(x) = work.pop() {
                    if body.insert(x) {
                        work.extend(preds[x].iter().copied());
                    }
                }
                match loops.iter_mut().find(|l| l.0 == h) {
                    Some(l) => {
                        l.1.extend(body);
                        l.2.push(b);
                    }
                    None => loops.push((h, body, alloc::vec![b])),
                }
            }
        }
        if loops.is_empty() {
            return;
        }
        // 块频率（分支权重以后由选指令带到机器分支上，现在只有启发式）
        let ssa = self.ssa();
        let freq = BlockFreq::new(ssa, roles, &blocks, &succs, &dom, |t, i| {
            let w = ssa.op(t).attrs().iter().find(|a| &*a.name == crate::behaviors::WEIGHTS)?.value.as_ref()?.dense_values()?;
            u64::try_from(*w.get(i)?).ok()
        });
        // 候选：会返回的调用（块以返回或跳转结束，不以 trap 结束），在循环里且不是每圈都走
        let mut calls: Vec<OpId> = Vec::new();
        for (k, &b) in blocks.iter().enumerate() {
            let Some(t) = self.ssa().block(b).ops().last() else { continue };
            if self.ssa().op(t).successors().is_empty() && !roles.is_ret(self.ssa(), t) {
                continue;
            }
            // 在循环里、相对循环头的频率低（冷调用）才拆：块频率见 [`BlockFreq`]
            if !loops.iter().any(|l| l.1.contains(&k)) || freq.relative(k) > COLD_REL {
                continue;
            }
            // 兼作终结符的调用（invoke）之后放不了拷贝，不拆
            calls.extend(self.ssa().block(b).ops().filter(|&o| o != t && roles.is_call(self.ssa(), o)));
        }
        let frontiers = dom.frontiers(&succs);
        self.split_values(&calls, &blocks, &index, &succs, &preds, &dom, &frontiers);
    }

    /// 跨候选调用活着的虚拟寄存器值批量拆开（见 [`Func::split_around_calls`]）：活跃分析在原程序上只做一次；每个值一次 SSA 重建，
    /// 定义是它自己与各调用之后拷回的值（调用之前拷一份，读那一点的到达定义）
    #[allow(clippy::too_many_arguments)]
    fn split_values(&mut self, calls: &[OpId], blocks: &[BlockId], index: &BTreeMap<BlockId, usize>, succs: &[Vec<usize>], preds: &[Vec<usize>], dom: &Dominators, frontiers: &[Vec<usize>]) {
        let isa = self.isa;
        let virt = |ssa: &SsaCfg<'_>, v: ValueId| isa.reg_of(ssa.value(v).ty()).is_some_and(|(_, n)| n.is_none());
        // 块级活跃（只看虚拟寄存器值；块参数在块头定义，跳转实参是终结符的 operand）：值编号后用位集
        let n = blocks.len();
        let mut ids: BTreeMap<ValueId, usize> = BTreeMap::new();
        {
            let ssa = self.ssa();
            for &b in blocks {
                for &a in ssa.block(b).args() {
                    if virt(ssa, a) {
                        let k = ids.len();
                        ids.entry(a).or_insert(k);
                    }
                }
                for o in ssa.block(b).ops() {
                    for &r in ssa.op(o).results() {
                        if virt(ssa, r) {
                            let k = ids.len();
                            ids.entry(r).or_insert(k);
                        }
                    }
                }
            }
        }
        let words = ids.len().div_ceil(64).max(1);
        let bit = |set: &[u64], i: usize| set[i / 64] >> (i % 64) & 1 == 1;
        let mut gen_: Vec<Vec<u64>> = vec![vec![0; words]; n];
        let mut kill: Vec<Vec<u64>> = vec![vec![0; words]; n];
        {
            let ssa = self.ssa();
            for k in 0..n {
                let ops: Vec<OpId> = ssa.block(blocks[k]).ops().collect();
                for &o in ops.iter().rev() {
                    for r in ssa.op(o).results() {
                        if let Some(&i) = ids.get(r) {
                            kill[k][i / 64] |= 1 << (i % 64);
                            gen_[k][i / 64] &= !(1 << (i % 64));
                        }
                    }
                    for x in ssa.op(o).operands() {
                        if let Some(&i) = ids.get(x) {
                            gen_[k][i / 64] |= 1 << (i % 64);
                        }
                    }
                }
                for a in ssa.block(blocks[k]).args() {
                    if let Some(&i) = ids.get(a) {
                        kill[k][i / 64] |= 1 << (i % 64);
                        gen_[k][i / 64] &= !(1 << (i % 64));
                    }
                }
            }
        }
        let mut live_in: Vec<Vec<u64>> = vec![vec![0; words]; n];
        let out_of = |live_in: &[Vec<u64>], k: usize| -> Vec<u64> {
            let mut o = vec![0; words];
            for &s in &succs[k] {
                for (a, b) in o.iter_mut().zip(&live_in[s]) {
                    *a |= *b;
                }
            }
            o
        };
        let mut changed = true;
        while changed {
            changed = false;
            for k in (0..n).rev() {
                let o = out_of(&live_in, k);
                let li: Vec<u64> = (0..words).map(|w| gen_[k][w] | (o[w] & !kill[k][w])).collect();
                if li != live_in[k] {
                    live_in[k] = li;
                    changed = true;
                }
            }
        }
        // 各值跨的候选调用（调用之后还活着、不是调用自己定义的）
        let mut across: BTreeMap<ValueId, Vec<OpId>> = BTreeMap::new();
        {
            let ssa = self.ssa();
            for &c in calls {
                let Some(cb) = ssa.op(c).parent_block() else { continue };
                let o = out_of(&live_in, index[&cb]);
                let mut live: BTreeSet<ValueId> = ids.iter().filter(|&(_, &i)| bit(&o, i)).map(|(&v, _)| v).collect();
                let ops: Vec<OpId> = ssa.block(cb).ops().collect();
                for &x in ops.iter().rev() {
                    if x == c {
                        break;
                    }
                    for r in ssa.op(x).results() {
                        live.remove(r);
                    }
                    for &y in ssa.op(x).operands() {
                        if ids.contains_key(&y) {
                            live.insert(y);
                        }
                    }
                }
                for r in ssa.op(c).results() {
                    live.remove(r);
                }
                for v in live {
                    across.entry(v).or_default().push(c);
                }
            }
        }
        let live_at = |k: usize, v: ValueId| ids.get(&v).is_some_and(|&i| bit(&live_in[k], i));
        for (v, cs) in across {
            // 跨的候选调用多了，补出的块参数（多前驱的循环头上）自己又被整个溢出，得不偿失：只拆跨得少的
            if cs.len() > SPLIT_MAX_CALLS {
                continue;
            }
            let Some(kd) = self.ssa().value(v).block().and_then(|b| index.get(&b).copied()) else { continue };
            let call_block = |ssa: &SsaCfg<'_>, c: OpId| ssa.op(c).parent_block().map(|b| index[&b]);
            let def_blocks: BTreeSet<usize> = cs.iter().filter_map(|&c| call_block(self.ssa(), c)).chain([kd]).collect();
            // 要补块参数的块：各定义块的迭代支配边界里 v 活着进来的
            let mut phis: BTreeSet<usize> = BTreeSet::new();
            let mut work: Vec<usize> = def_blocks.iter().copied().collect();
            while let Some(x) = work.pop() {
                for &f in &frontiers[x] {
                    if live_at(f, v) && phis.insert(f) {
                        work.push(f);
                    }
                }
            }
            // 补块参数要改前驱的跳转：都认识才拆
            let known = phis.iter().all(|&f| {
                preds[f].iter().all(|&p| {
                    let Some(t) = self.ssa().block(blocks[p]).ops().last() else { return false };
                    let ss = self.ssa().op(t).successors().to_vec();
                    ss.iter().enumerate().all(|(i, &s)| {
                        s != blocks[f] || self.branches.operands(self.ssa(), t, i).is_some_and(|xs| self.branches.can_pass(self.ssa(), t, i, xs.len() + 1))
                    })
                })
            });
            if !known {
                continue;
            }
            let ty = self.ssa().value(v).ty().clone();
            // 第一步：各调用前后的拷贝（调用前那份先读 v，到达定义定了再改）
            let mut copies: Vec<(OpId, ValueId)> = Vec::new();
            let mut backs: Vec<(usize, OpId, ValueId)> = Vec::new();
            for &c in &cs {
                let Some(kc) = call_block(self.ssa(), c) else { continue };
                let mut cur = Cursor { at: At::Before(c) };
                let s = self.isa.mv(&mut self.cx, &mut cur, v, 0);
                self.cx.ssa.value_mut(s).set_ty(ty.clone());
                let mut cur = Cursor { at: At::After(c) };
                let v2 = self.isa.mv(&mut self.cx, &mut cur, s, 0);
                self.cx.ssa.value_mut(v2).set_ty(ty.clone());
                let (Some(sc), Some(bc)) = (self.ssa().value(s).defining_op(), self.ssa().value(v2).defining_op()) else { continue };
                copies.push((sc, s));
                backs.push((kc, bc, v2));
            }
            let params: BTreeMap<usize, ValueId> = phis.iter().map(|&f| (f, self.cx.ssa.block_mut(blocks[f]).add_arg(ty.clone(), None))).collect();
            // 块内各定义的位置（块参数为 0、op 为序号 + 1）
            let mut pos: BTreeMap<OpId, usize> = BTreeMap::new();
            for &k in &def_blocks {
                for (i, o) in self.ssa().block(blocks[k]).ops().enumerate() {
                    pos.insert(o, i + 1);
                }
            }
            let v_pos = self.ssa().value(v).defining_op().map_or(0, |d| pos.get(&d).copied().unwrap_or(0));
            // 块 `k` 里位置 `p` 之前的最后一个定义
            let in_block = |k: usize, p: usize| -> Option<ValueId> {
                let mut best: Option<(usize, ValueId)> = None;
                if k == kd && v_pos < p {
                    best = Some((v_pos, v));
                }
                for &(kb, bc, v2) in &backs {
                    let q = pos.get(&bc).copied().unwrap_or(0);
                    if kb == k && q < p && best.is_none_or(|(b, _)| q > b) {
                        best = Some((q, v2));
                    }
                }
                best.map(|(_, x)| x)
            };
            let end_def = |k: usize| -> ValueId {
                let mut x = k;
                loop {
                    if let Some(d) = in_block(x, usize::MAX) {
                        return d;
                    }
                    if let Some(&p) = params.get(&x) {
                        return p;
                    }
                    match dom.idom[x] {
                        Some(i) if i != x => x = i,
                        _ => return v,
                    }
                }
            };
            let start_def = |k: usize| -> ValueId {
                if let Some(&p) = params.get(&k) {
                    return p;
                }
                match dom.idom[k] {
                    Some(i) if i != k => end_def(i),
                    _ => v,
                }
            };
            let at = |k: usize, o: OpId| -> ValueId {
                match pos.get(&o) {
                    Some(&p) if def_blocks.contains(&k) => in_block(k, p).unwrap_or_else(|| start_def(k)),
                    _ => start_def(k),
                }
            };
            // 第二步：调用前的拷贝读到达定义；各使用处改读到达定义
            let fixes: Vec<(OpId, ValueId)> = copies.iter().filter_map(|&(sc, _)| self.ssa().op(sc).parent_block().map(|b| (sc, at(index[&b], sc)))).collect();
            let uses: Vec<(OpId, usize)> = self.ssa().value(v).uses().iter().map(|u| (u.op, u.index as usize)).filter(|(o, _)| !copies.iter().any(|&(sc, _)| sc == *o)).collect();
            let mut sets: Vec<(OpId, usize, ValueId)> = Vec::new();
            for (o, i) in uses {
                let Some(ob) = self.ssa().op(o).parent_block() else { continue };
                let r = at(index[&ob], o);
                if r != v {
                    sets.push((o, i, r));
                }
            }
            // 新块参数的各进边实参
            let mut edges: Vec<(OpId, usize, ValueId)> = Vec::new();
            for &f in params.keys() {
                // 同一前驱经两个后继槽跳来时在 preds 里出现两次：去重，各槽各补一次
                let ps: BTreeSet<usize> = preds[f].iter().copied().collect();
                for p in ps {
                    let Some(t) = self.ssa().block(blocks[p]).ops().last() else { continue };
                    for (i, &s) in self.ssa().op(t).successors().iter().enumerate() {
                        if s == blocks[f] {
                            edges.push((t, i, end_def(p)));
                        }
                    }
                }
            }
            for (sc, r) in fixes {
                self.cx.ssa.op_mut(sc).set_operand(0, r);
            }
            for (o, i, r) in sets {
                self.cx.ssa.op_mut(o).set_operand(i, r);
            }
            for (t, i, r) in edges {
                let mut xs = self.branches.operands(self.ssa(), t, i).unwrap_or_default();
                xs.push(r);
                self.branches.set_operands(self.cx.ssa, t, i, xs);
            }
        }
    }

    /// 第 2 步：多后继的跳转里，带实参的边与通往多前驱块（入口块算多一个前驱）的边拆出一个块
    fn split_edges(&mut self) -> Result<(), String> {
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        let mut preds: BTreeMap<BlockId, usize> = BTreeMap::new();
        preds.insert(blocks[0], 1);
        for &b in &blocks {
            let Some(t) = self.ssa().block(b).ops().last() else { continue };
            for &s in self.ssa().op(t).successors() {
                *preds.entry(s).or_default() += 1;
            }
        }
        for b in blocks {
            let Some(t) = self.ssa().block(b).ops().last() else { continue };
            let succs = self.ssa().op(t).successors().to_vec();
            if succs.len() < 2 {
                continue;
            }
            let fall = self.isa.roles().fall(self.ssa(), t);
            for (i, &s) in succs.iter().enumerate() {
                let args = self.branches.operands(self.ssa(), t, i);
                let has_args = args.as_ref().is_none_or(|a| !a.is_empty());
                if !has_args && preds.get(&s).copied().unwrap_or(0) < 2 {
                    continue;
                }
                let args = args.ok_or_else(|| format!("`{}` 给后继传参的方式不认识", self.ssa().op(t).name()))?;
                // 落空的后继须紧跟在后：新块插在本块之后，再落空到原来的后继；其余新块放在函数末尾
                let e = if fall == Some(i) {
                    let at = self.ssa().region(self.region).blocks().iter().position(|&x| x == b).expect("本 region 的块");
                    self.cx.ssa.region_mut(self.region).insert_block(at + 1)
                } else {
                    self.cx.ssa.region_mut(self.region).add_block()
                };
                let mut c = Cursor { at: At::End(e) };
                self.isa.jump(&mut self.cx, &mut c, s, fall == Some(i));
                let j = self.ssa().block(e).ops().last().expect("刚放的跳转");
                if !self.branches.set_operands(self.cx.ssa, j, 0, args) || !self.branches.set_operands(self.cx.ssa, t, i, Vec::new()) {
                    return Err(format!("改不了 `{}` 传给后继的实参", self.ssa().op(t).name()));
                }
                self.cx.ssa.op_mut(t).set_successor(i, e);
            }
        }
        Ok(())
    }

    /// 整数溢出槽改放进寄存器（[`Isa::spill_class`] 那一类里函数没用到的）：槽 → 寄存器，用得最多的槽先放。
    /// 不含调用的函数先用调用者保存的，含调用的只用被调用者保存的（序言里保存）
    fn spill_regs(&self, prog: &Prog, out: &Output, regs: &RegFile) -> Result<BTreeMap<usize, u8>, String> {
        let Some(class) = self.isa.spill_class() else { return Ok(BTreeMap::new()) };
        let Some(k) = regs.class(class) else { return Ok(BTreeMap::new()) };
        let mut used: BTreeSet<u8> = BTreeSet::new();
        let mut hot: BTreeMap<usize, usize> = BTreeMap::new();
        let mut other: BTreeSet<usize> = BTreeSet::new();
        let mut calls = false;
        let note = |l: Loc, used: &mut BTreeSet<u8>| {
            if let Loc::Reg(c, n) = l
                && class_of(c) == class
            {
                used.insert(n);
            }
        };
        for bi in 0..prog.num_blocks() {
            for item in out.block_insts_and_edits(prog, regalloc2::Block::new(bi)) {
                match item {
                    InstOrEdit::Edit(Edit::Move { from, to }) => {
                        let (from, to) = (Loc::of(*from)?, Loc::of(*to)?);
                        note(from, &mut used);
                        note(to, &mut used);
                        match (from, to) {
                            (Loc::Slot(s), Loc::Reg(c, _)) | (Loc::Reg(c, _), Loc::Slot(s)) if class_of(c) == RegClass::Int => *hot.entry(s).or_default() += 1,
                            (Loc::Slot(s), _) | (_, Loc::Slot(s)) => {
                                other.insert(s);
                            }
                            _ => {}
                        }
                    }
                    InstOrEdit::Inst(inst) => {
                        for &a in out.inst_allocs(inst) {
                            note(Loc::of(a)?, &mut used);
                        }
                        calls |= prog.clobbers(inst) != PRegSet::empty();
                    }
                }
            }
        }
        let free: Vec<u8> = if calls { k.callee.clone() } else { k.caller.iter().chain(&k.callee).copied().collect() };
        let free: Vec<u8> = free.into_iter().filter(|n| !used.contains(n)).collect();
        let mut slots: Vec<(usize, usize)> = hot.into_iter().filter(|(s, _)| !other.contains(s)).collect();
        slots.sort_by_key(|&(s, n)| (core::cmp::Reverse(n), s));
        Ok(slots.into_iter().map(|(s, _)| s).zip(free).collect())
    }

    /// 第 4 步：按 regalloc2 的结果改 IR（`slots`：溢出槽区起点；`in_regs`：改放进寄存器的槽）。返回用到的被调用者保存寄存器
    fn rewrite(&mut self, prog: &Prog, out: &Output, regs: &RegFile, slots: i64, in_regs: &BTreeMap<usize, u8>) -> Result<BTreeSet<(RegClass, u8)>, String> {
        let mut ends: Vec<Option<State>> = vec![None; prog.num_blocks()];
        let mut saved: BTreeSet<(RegClass, u8)> = BTreeSet::new();
        let note = |l: Loc, saved: &mut BTreeSet<(RegClass, u8)>| {
            if let Loc::Reg(c, n) = l {
                let class = class_of(c);
                if regs.is_callee(class, n) {
                    saved.insert((class, n));
                }
            }
        };
        for bi in prog.rpo() {
            let block = prog.block(bi);
            let mut st = if bi == 0 {
                State::default()
            } else {
                prog.preds(bi).iter().find_map(|p| ends[p.index()].clone()).ok_or_else(|| format!("块 {bi} 的前驱都还没处理"))?
            };
            let mut c = Cursor { at: At::Start(block) };
            for item in out.block_insts_and_edits(prog, regalloc2::Block::new(bi)) {
                match item {
                    InstOrEdit::Edit(Edit::Move { from, to }) => {
                        let (from, to) = (Loc::of(*from)?, Loc::of(*to)?);
                        note(to, &mut saved);
                        self.edit(prog, &mut st, &mut c, from, to, slots, in_regs, regs)?;
                    }
                    InstOrEdit::Inst(inst) => {
                        let allocs = out.inst_allocs(inst);
                        let op = prog.op_of(inst);
                        // 先读：operand 换成所在寄存器里的值；伪指令记下入口参数 / 块参数在哪
                        for (k, slot) in prog.slots(inst).iter().enumerate() {
                            let l = Loc::of(allocs[k])?;
                            match *slot {
                                Slot::Arg(v, vr) => {
                                    st.at.insert(l, Held { vregs: vec![vr], value: Some(v) });
                                }
                                Slot::Param(vr) => match st.at.get_mut(&l) {
                                    Some(h) => h.vregs.push(vr),
                                    None => return Err(format!("块参数 {vr:?} 所在的 {l:?} 里什么都没有")),
                                },
                                Slot::Use(i, vr) => {
                                    let v = st.value(l, vr)?;
                                    let o = op.expect("真指令");
                                    if self.ssa().op(o).operand(i) != v {
                                        self.cx.ssa.op_mut(o).set_operand(i, v);
                                    }
                                }
                                Slot::Def(..) => {}
                            }
                        }
                        // 重复的 operand 跟头一次出现的那个
                        if let Some(o) = op {
                            for &(i, first) in prog.dups(inst) {
                                let v = self.ssa().op(o).operand(first);
                                if self.ssa().op(o).operand(i) != v {
                                    self.cx.ssa.op_mut(o).set_operand(i, v);
                                }
                            }
                        }
                        // 调用破坏的寄存器里不再有东西
                        for r in prog.clobbers(inst) {
                            st.at.remove(&Loc::Reg(r.class() as u8, r.hw_enc() as u8));
                        }
                        // 再写：结果的类型换成分到的寄存器
                        for (k, slot) in prog.slots(inst).iter().enumerate() {
                            let Slot::Def(i, vr) = *slot else { continue };
                            let l = Loc::of(allocs[k])?;
                            let Loc::Reg(_, n) = l else { return Err(String::from("结果被分到了栈槽")) };
                            note(l, &mut saved);
                            let o = op.expect("真指令");
                            let r = self.ssa().op(o).result(i);
                            let t = self.isa.assign(self.ssa().value(r).ty(), n);
                            self.cx.ssa.value_mut(r).set_ty(t);
                            st.at.insert(l, Held { vregs: vec![vr], value: Some(r) });
                        }
                        if let Some(o) = op {
                            c.at = At::After(o);
                        }
                    }
                }
            }
            ends[bi] = Some(st);
        }
        Ok(saved)
    }

    /// regalloc2 的一次搬运：寄存器间拷贝、读栈槽、写栈槽（`in_regs` 里的槽是另一类的寄存器，跨类拷贝）
    #[allow(clippy::too_many_arguments)]
    fn edit(&mut self, prog: &Prog, st: &mut State, c: &mut Cursor, from: Loc, to: Loc, slots: i64, in_regs: &BTreeMap<usize, u8>, regs: &RegFile) -> Result<(), String> {
        let held = st.at.get(&from).cloned().ok_or_else(|| format!("搬运的源 {from:?} 里什么都没有"))?;
        let sp1 = self.sp1;
        let value = match (from, to) {
            (Loc::Reg(..), Loc::Reg(_, n)) => Some(self.isa.mv(&mut self.cx, c, held.value.expect("寄存器里有值"), n)),
            (Loc::Slot(s), Loc::Reg(_, n)) if in_regs.contains_key(&s) => {
                let ty = self.isa.assign(self.ssa().value(prog.value(held.vregs[0])).ty(), n);
                Some(self.isa.cross_mv(&mut self.cx, c, held.value.expect("寄存器里有值"), &ty, n))
            }
            (Loc::Reg(..), Loc::Slot(s)) if in_regs.contains_key(&s) => {
                let class = self.isa.spill_class().expect("有改放进寄存器的槽");
                let n = in_regs[&s];
                let ty = phys(self.isa, regs, class, n);
                Some(self.isa.cross_mv(&mut self.cx, c, held.value.expect("寄存器里有值"), &ty, n))
            }
            (Loc::Slot(s), Loc::Reg(_, n)) => {
                // 共用这个位置的值里最宽的（同宽取头一个）：块参数比跳转实参宽时按块参数读满
                let widest = held.vregs.iter().map(|&vr| prog.value(vr)).fold(None, |best: Option<ValueId>, v| match best {
                    Some(b) if self.isa.reg_bytes(self.ssa().value(v).ty()) <= self.isa.reg_bytes(self.ssa().value(b).ty()) => Some(b),
                    _ => Some(v),
                });
                let v = widest.ok_or_else(|| format!("栈槽 {s} 里没有值"))?;
                let ty = self.isa.assign(self.ssa().value(v).ty(), n);
                Some(self.isa.load(&mut self.cx, c, &ty, sp1, slots + 8 * s as i64, n))
            }
            (Loc::Reg(..), Loc::Slot(s)) => {
                self.isa.spill(&mut self.cx, c, held.value.expect("寄存器里有值"), sp1, slots + 8 * s as i64);
                None
            }
            (Loc::Slot(_), Loc::Slot(_)) => return Err(String::from("regalloc2 给了栈槽到栈槽的搬运")),
        };
        st.at.insert(to, Held { vregs: held.vregs, value });
        Ok(())
    }

    /// 删掉块参数与跳转实参（值已经在形参该在的位置了）
    fn drop_args(&mut self, prog: &Prog) -> Result<(), String> {
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        for &b in &blocks {
            let Some(t) = self.ssa().block(b).ops().last() else { continue };
            for i in 0..self.ssa().op(t).successors().len() {
                if self.branches.operands(self.ssa(), t, i).is_some_and(|a| !a.is_empty()) && !self.branches.set_operands(self.cx.ssa, t, i, Vec::new()) {
                    return Err(format!("改不了 `{}` 传给后继的实参", self.ssa().op(t).name()));
                }
            }
        }
        for &b in &blocks[1..] {
            for i in (0..self.ssa().block(b).args().len()).rev() {
                let a = self.ssa().block(b).args()[i];
                if self.ssa().value(a).has_uses() {
                    return Err(format!("块参数 {a:?}（{:?}）还有使用者", prog.vreg(a)));
                }
                self.cx.ssa.block_mut(b).erase_arg(i);
            }
        }
        Ok(())
    }

    /// 没人用（跳转实参也算用）的结果写"丢弃"寄存器（只限原来是虚拟寄存器的结果）
    fn sink(&mut self, prog: &Prog, regs: &RegFile) {
        for &r in prog.virtual_defs() {
            if self.ssa().value(r).has_uses() {
                continue;
            }
            let Some((class, _)) = self.isa.reg_of(self.ssa().value(r).ty()) else { continue };
            if let Some(z) = regs.class(class).and_then(|k| k.sink) {
                let t = self.isa.assign(self.ssa().value(r).ty(), z);
                self.cx.ssa.value_mut(r).set_ty(t);
            }
        }
    }
}

/// 类 `class` 的物理寄存器 `n` 的类型（取该类的缺省类型）
fn phys(isa: &impl Isa, regs: &RegFile, class: RegClass, n: u8) -> Type<'static> {
    let k = regs.class(class).expect("寄存器表里有这一类");
    isa.assign(&k.ty, n)
}

/// `RegClass as u8` 的反过来
fn class_of(c: u8) -> RegClass {
    match c {
        0 => RegClass::Int,
        1 => RegClass::Float,
        _ => RegClass::Vector,
    }
}
