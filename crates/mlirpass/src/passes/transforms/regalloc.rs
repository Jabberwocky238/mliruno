//! 寄存器分配与栈帧的通用部分，不是 pass。分配交给 unoalloc（Ion）；各目标（`riscv_regalloc.rs`、`aarch64_regalloc.rs`）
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
//! 3. 交给 unoalloc（[`Prog`]）：寄存器类型的值是 vreg；物理寄存器的值（实参、返回值、调用的隐式结果等）是固定约束，
//!    不可分配的寄存器（零寄存器、sp、帧指针等）的值不参与；读改写的结果复用绑定的 operand；调用破坏调用者保存的寄存器。
//! 4. 按结果改 IR（[`Func::rewrite`]）：按逆后序逐块记"每个位置（寄存器 / 栈槽）放着哪些 vreg、对应 IR 里哪个值"，
//!    unoalloc 的搬运落成拷贝 / 读写栈槽，operand 换成所在寄存器里的值，结果的类型换成分到的寄存器；
//!    之后删掉块参数与跳转实参（值已经在该在的寄存器里）。没人用的结果写"丢弃"寄存器（[`ClassRegs::sink`]）。
//!    目标给了 [`Isa::spill_class`] 时，整数的溢出槽先放进那类里函数没用到的寄存器（[`Func::spill_regs`]），搬运是跨类拷贝。
//! 5. 栈帧（`N` 为 16 的倍数，`sp1 = sp_in - N`）：`[sp1, sp1 + O)` 是调用时栈上实参区（选指令用"sp 拷到 sp"
//!    标出"调用时的 sp"），之后是溢出槽、用到的被调用者保存寄存器与调用方的帧指针；`[sp_in - A, sp_in)` 是选指令放好的
//!    帧对象（`sp_in - 偏移`）。函数里用到 `sp_in` 的地方（帧对象、栈上传进来的实参）换成帧指针 `fp = sp_in`；
//!    返回前把返回地址拷进返回地址寄存器，恢复被调用者保存寄存器、帧指针与 sp。没用到 `sp_in` 就不用帧指针。

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, FunctionType, IdMap, IdSet, IntoStatic, Op, OpId, RegionId, Type, ValueId};
use mlirformat::dialects::func;
use mlirformat::{At, Dialects, Exec, Mapping, SsaCfg};
use unoalloc::{Algorithm, Allocation, Edit, InstOrEdit, Machine, MachineEnv, Output, PReg, PRegSet, RegClass, RegWidth, RegallocOptions, VReg};

use crate::passes::dialects::{Cfg, loops};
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
        let op = self.dialects.create_op(self.ssa, t, c.at);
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
#[derive(Clone)]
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
#[derive(Clone)]
pub(super) struct RegFile {
    pub(super) classes: Vec<ClassRegs>,
    /// 栈指针、帧指针、返回地址寄存器（都在 `RegClass::Int`；x86 的返回地址在栈上，没有返回地址寄存器）
    pub(super) sp: u8,
    pub(super) fp: u8,
    pub(super) lr: Option<u8>,
}

impl RegFile {
    fn class(&self, c: RegClass) -> Option<&ClassRegs> {
        self.classes.iter().find(|k| k.class == c)
    }

    /// 去掉寄存器 `c` / `n`（不参与分配）的寄存器表
    fn without(&self, c: RegClass, n: u8) -> RegFile {
        let mut r = self.clone();
        for k in r.classes.iter_mut().filter(|k| k.class == c) {
            k.caller.retain(|&x| x != n);
            k.callee.retain(|&x| x != n);
        }
        r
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

    /// 分配器的机器描述：各类寄存器、位宽（溢出槽单元数由位宽推出）
    /// 元组类（`tuples`）的首单元：各单元都可分配才行，都是调用者保存的优先
    fn env<I: Isa>(&self, tuples: &[Tuple]) -> MachineEnv {
        let mut preferred = [PRegSet::empty(); RegClass::MAX_CLASSES];
        let mut non_preferred = [PRegSet::empty(); RegClass::MAX_CLASSES];
        for k in &self.classes {
            for &n in &k.caller {
                preferred[k.class.index()].add(PReg::new(usize::from(n), k.class));
            }
            for &n in &k.callee {
                non_preferred[k.class.index()].add(PReg::new(usize::from(n), k.class));
            }
        }
        let mut env = MachineEnv::new().class::<I::IntWidth>(RegClass::Int, preferred[0], non_preferred[0]).class::<I::FloatWidth>(RegClass::Float, preferred[1], non_preferred[1]);
        for t in tuples {
            let Some(k) = self.class(t.base) else { continue };
            let (mut pre, mut non) = (PRegSet::empty(), PRegSet::empty());
            for first in 0..t.modulus {
                let units: Vec<u8> = (0..t.n).map(|i| (first + i) % t.modulus).collect();
                if units.iter().all(|u| k.caller.contains(u)) {
                    pre.add(PReg::new(usize::from(first), t.class));
                } else if units.iter().all(|u| k.caller.contains(u) || k.callee.contains(u)) {
                    non.add(PReg::new(usize::from(first), t.class));
                }
            }
            env = env.tuple(t.class, t.base, t.n, t.modulus, pre, non);
        }
        env
    }
}

/// 寄存器元组类：`n` 个编号连续（模 `modulus` 绕回）的 `base` 类寄存器，首寄存器的编号作元组的编号
#[derive(Clone, Copy)]
pub(super) struct Tuple {
    pub(super) class: RegClass,
    pub(super) base: RegClass,
    pub(super) n: u8,
    pub(super) modulus: u8,
}

/// 元组伪 op
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TupleOp {
    /// 组元组：结果早定义（不与各输入共用寄存器），分配后输入不在对应单元上时先拷过去
    Make,
    /// 取第几个单元：结果不在那个单元上时，分配后从那个单元拷过去
    Get(u8),
}

/// 位置 `l`（类 `class` 的值所在）占的各基本位置：元组类的寄存器 / 栈槽展开成各单元的，其余就是它自己
fn pieces(env: &MachineEnv, class: RegClass, l: Loc) -> Vec<Loc> {
    let units: Vec<PReg> = env.units(PReg::new(0, class)).collect();
    if units.len() <= 1 {
        return vec![l];
    }
    match l {
        Loc::Reg(_, n) => env.units(PReg::new(usize::from(n), class)).map(|u| Loc::Reg(u.class().index() as u8, u.hw_enc() as u8)).collect(),
        Loc::Slot(s) => {
            let step = env.spillslot_size(units[0].class());
            (0..units.len()).map(|i| Loc::Slot(s + i * step)).collect()
        }
    }
}

/// 目标的发射：寄存器类型，以及分配之后要补的指令怎么出
pub(super) trait Isa {
    /// 整数寄存器的位宽（溢出槽单元 64 位，单元数由 unoalloc 按位宽推出）
    type IntWidth: RegWidth;
    /// 浮点 / 向量寄存器的位宽（x86 的 xmm、aarch64 的 q 是 128 位，溢出槽占 2 个单元）
    type FloatWidth: RegWidth;
    /// 寄存器表；`with_fp`：帧指针可分配（函数没用到帧指针）
    fn regs(&self, with_fp: bool) -> RegFile;
    /// 函数 `region` 用的寄存器表（缺省同 [`Isa::regs`]；aarch64 在有向量值时不用只保存低半的 v8–v15）
    fn regs_in(&self, _ssa: &SsaCfg<'_>, _region: RegionId, with_fp: bool) -> RegFile {
        self.regs(with_fp)
    }
    /// 大偏移现算地址用的临时寄存器（类、编号）与栈上偏移的上限（字节）：分配器先把它当普通寄存器用，分配后栈帧可能超过
    /// 上限时不用它重分一次（同 LLVM 不固定预留，只在大栈帧里借；[`Job::allocate`]）。缺省没有
    fn addr_scratch(&self) -> Option<(RegClass, u8, i64)> {
        None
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
    /// 把 `v` 存到 `base + off`（槽的大小由 [`Isa::IntWidth`] / [`Isa::FloatWidth`] 推出）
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

    /// `op` 除了常量（[`MachineOp::remat`]）之外也能在别处原样重算：不读寄存器，或只读同一条重算链上的值、永不改变的
    /// 寄存器（零寄存器）。aarch64：`adrp`、`add :lo12:sym`（读 `adrp`）、`orr` 立即数读零寄存器（读回溢出值时重算，见
    /// [`Func::remat_chain`]）
    fn remat_op(&self, _ssa: &SsaCfg<'_>, _op: OpId) -> bool {
        false
    }

    /// 后变址（读写后基址加常量，如 aarch64 的 `str x, [x1], #16`）的增量；不是后变址给 `None`
    fn post_inc(&self, _ssa: &SsaCfg<'_>, _op: OpId) -> Option<i64> {
        None
    }

    /// "基址 + 常量" `op`（`add` / `sub` 立即数）改以 `to` 为基址、常量加 `delta`，在 `c` 处新建一条，给出结果（原来的不动）；
    /// 放不下给 `None`
    fn readd(&self, _cx: &mut Cx<'_, '_>, _c: &mut Cursor, _op: OpId, _to: ValueId, _delta: i64) -> Option<ValueId> {
        None
    }
    /// 不带实参地跳到 `dest`（`fall`：落空，`dest` 紧跟在后）
    fn jump(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, dest: BlockId, fall: bool);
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
    /// 以 `base` 为基址、带立即数偏移的 op `op` 能改成以 `to` 为基址、偏移加 `delta`；`apply` 时就地改写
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
    /// 寄存器元组类（缺省没有）：分配器按单元查冲突、把元组的搬运拆成逐个单元的；只有给了元组类的目标才会调下面几个元组方法
    fn tuples(&self) -> Vec<Tuple> {
        Vec::new()
    }
    /// `op` 是组元组 / 取元组单元的伪 op
    fn tuple_op(&self, _ssa: &SsaCfg<'_>, _op: OpId) -> Option<TupleOp> {
        None
    }
    /// 就位地取元组 `tuple`（已分到寄存器）的第 `i` 个单元：结果就是那个单元本身，不出指令
    fn tuple_get(&self, _cx: &mut Cx<'_, '_>, _c: &mut Cursor, _tuple: ValueId, _i: u8) -> ValueId {
        unreachable!("目标没有寄存器元组")
    }
    /// 就位地组元组：`parts` 依次就是类型 `ty`（带首单元编号）的各单元，不出指令
    fn tuple_make(&self, _cx: &mut Cx<'_, '_>, _c: &mut Cursor, _parts: &[ValueId], _ty: &Type<'_>) -> ValueId {
        unreachable!("目标没有寄存器元组")
    }
    /// 元组类型 `t` 的一个单元单独放在寄存器 `n` 时的类型（单元单独读回栈槽用）
    fn tuple_part_ty(&self, _t: &Type<'_>, _n: u8) -> Type<'static> {
        unreachable!("目标没有寄存器元组")
    }
    /// 比较的操作数是符号扩展、标志的使用者都只看扩展前后一致的条件时，改成直接比较扩展前的窄值（`MLIRUNO_EXP_CMPNARROW`），
    /// 扩展没人用了就删；改了为真
    fn narrow_ext_cmp(&self, _cx: &mut Cx<'_, '_>, _op: OpId) -> bool {
        false
    }
    /// `op` 算的是（某值 + 立即数）时给出（那个值，立即数）（[`Func::iv_rebase`]）
    fn imm_offset(&self, _ssa: &SsaCfg<'_>, _op: OpId) -> Option<(ValueId, i64)> {
        None
    }
}

/// 跑在 `op` 里每个有函数体的 `func.func` 上；入口块添了 live-in 参数时签名跟着改。
/// `fast`：用 unoalloc 的 Fastalloc（O0：分配快、产物差些，同 LLVM `-O0` 的 fast 分配器），否则用 Ion
/// 各函数分三相：准备（改 SSA，到 [`Prog`] 建好为止）→ 分配（只读 [`Prog`]，纯计算）→ 收尾（按分配结果改写、建帧）。
/// 先依次准备全部函数，分配交给 `exec` 并行，再按原顺序依次收尾。函数之间没有共享状态（各函数只改自己的区域、
/// 编号只增不复用），产物与逐个函数串行做逐字节相同（统筹核过：开 / 关、线程数 1 / 4，release、dev 全 bench）
pub(super) fn run<I: Isa>(ssa: &mut SsaCfg<'_>, dialects: &Dialects, op: OpId, isa: &I, fast: bool, exp: Exp, exec: &dyn Exec) -> Result<(), String> {
    let algorithm = if fast { Algorithm::Fastalloc } else { Algorithm::Ion };
    let branches = BranchTable::machine();
    let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<func::FuncOp>() && !ssa.region(ssa.op(o).region(0)).blocks().is_empty()).collect();
    let mut pending = Vec::with_capacity(funcs.len());
    for &f in &funcs {
        let r = ssa.op(f).region(0);
        pending.push(Func::new(ssa, dialects, r, isa, &branches, exp).prepare(algorithm)?);
    }
    let mut outs = Vec::with_capacity(pending.len());
    exec.execute_ordered(pending.iter().map(|(_, job)| move || job.allocate()).collect(), |o| outs.push(o));
    // 诊断（MLIRUNO_COALESCE_STATS，不改产物）：每个函数分配前块参数与实参合并的计数 [合上, 重叠, 约束, 复杂度]（unoalloc
    // `Output::coalesce`），往 stderr 打一行
    let stats = std::env::var_os("MLIRUNO_COALESCE_STATS").is_some();
    for ((f, (parked, job)), out) in funcs.into_iter().zip(pending).zip(outs) {
        if stats && let Ok(o) = &out {
            let name = ssa.op(f).get::<func::FuncOp>().map(|x| x.sym_name.to_string()).unwrap_or_default();
            let [m, ov, c, cx, ov_from, ov_to, group, sibling] = o.coalesce;
            if std::env::var_os("MLIRUNO_COALESCE_FAILS").is_some() {
                for r in &o.coalesce_fails {
                    std::eprintln!("coalesce-fail\t{name}\tfrom_block={}\tto_block={}\tfrom_v={}\tto_v={}\twhy={}\tclash_from_v={}\tclash_to_v={}", r[0], r[1], r[2], r[3], r[4], r[5] as i64, r[6] as i64);
                }
            }
            std::eprintln!("coalesce\t{name}\tmerged={m}\toverlap={ov}\tconstraint={c}\tcomplexity={cx}\told_live_at_new_def={ov_from}\tnew_live_at_old_def={ov_to}\tgroup_conflict={group}\tsibling_param={sibling}");
        }
        Func::resume(ssa, dialects, isa, &branches, parked).finish(job, out?)?;
        retype(ssa, f)?;
    }
    Ok(())
}

/// 分配之后函数 `f` 的类型：参数取入口块参数（已是物理寄存器类型），没有结果
fn retype(ssa: &mut SsaCfg<'_>, f: OpId) -> Result<(), String> {
    let entry = ssa.region(ssa.op(f).region(0)).blocks()[0];
    let inputs: Vec<Type<'static>> = ssa.block(entry).args().iter().map(|&a| ssa.value(a).ty().clone().into_static()).collect();
    if let Some(mut func) = ssa.op(f).get::<func::FuncOp>() {
        func.function_type = Type::Function(Box::new(FunctionType { inputs, results: Vec::new() }));
        ssa.op_mut(f).update(&func).map_err(|e| format!("{e:?}"))?;
    }
    Ok(())
}

/// 一个函数准备好之后交给分配器的输入，以及收尾还要用的局部量（不借 SSA，可以跨线程）
struct Job {
    regs: RegFile,
    entry: BlockId,
    sp_in: ValueId,
    frame: i64,
    fp: Option<ValueId>,
    prog: Prog,
    env: MachineEnv,
    opts: RegallocOptions,
    /// 不用大偏移临时寄存器的机器描述、栈上偏移上限、溢出区之下已占的字节（出参区等，[`Isa::addr_scratch`]）
    retry: Option<(MachineEnv, i64, i64)>,
}

impl Job {
    /// 跑分配器（纯计算，只读本函数的 [`Prog`]）。溢出槽与保存寄存器的偏移上界（溢出区之下已占的 + 溢出槽 × 8 + 保存寄存器
    /// 与对齐的余量）超过大偏移临时寄存器的偏移上限时，不用它重分一次：大偏移的溢出读写要它现算地址。帧对象（大数组等）
    /// 放在溢出区和保存区之上，按指针访问，不经这条路，不算
    fn allocate(&self) -> Result<Output, String> {
        let out = unoalloc::run(&self.prog, &self.env, &self.opts).map_err(|e| format!("unoalloc：{e:?}"))?;
        if let Some((env, limit, below)) = &self.retry
            && below + 8 * out.num_spillslots as i64 + 512 > *limit
        {
            return unoalloc::run(&self.prog, env, &self.opts).map_err(|e| format!("unoalloc：{e:?}"));
        }
        Ok(out)
    }
}

/// [`Func`] 去掉对 SSA 的借用后的状态：准备和收尾之间放着
struct Parked {
    region: RegionId,
    sp1: ValueId,
    used: i64,
    ra_loads: Vec<OpId>,
    ra_slot: Option<i64>,
    tail_ok: bool,
    ra_store: Option<OpId>,
    exp: Exp,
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
            return Ok(Loc::Reg(r.class().index() as u8, r.hw_enc() as u8));
        }
        a.as_stack().map(|s| Loc::Slot(s.index())).ok_or_else(|| String::from("unoalloc 给了空的位置"))
    }
}

/// 一个位置里放着什么：哪些 vreg（块参数与传给它的实参可同在一处），在寄存器里时对应 IR 里的哪个值
#[derive(Clone)]
struct Held {
    vregs: Vec<VReg>,
    value: Option<ValueId>,
    /// 放的是元组的一个单元时：第几个，以及 `value` 是整个元组（单元就位在这里）还是单独的这个单元
    part: Option<Part>,
}

/// 元组的一个单元
#[derive(Clone, Copy)]
struct Part {
    index: u8,
    whole: bool,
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
            _ => Err(format!("unoalloc 说 {v:?} 在 {l:?}，这里记的不是它")),
        }
    }
}


/// 寄存器分配的试验开关（验证中，默认关）：环境变量设了才开，建 pass 时读一次（[`Exp::read`]），随 [`run`] 传下去
#[derive(Clone, Copy, Default)]
pub(super) struct Exp {
    /// `MLIRUNO_EXP_CMPNARROW`：比较符号扩展后的值改成比较扩展前的窄值（[`Isa::narrow_ext_cmp`]）
    cmp_narrow: bool,
    /// `MLIRUNO_EXP_TAILDUP`：小的返回块复制进无条件跳转到它的前驱（[`Func::tail_dup_ret`]）
    tail_dup_ret: bool,
    /// `MLIRUNO_EXP_ARGREDIR`：入口参数拷进虚拟寄存器、两者跨调用活着时，参数别处的用处改用拷贝（不加提示），
    /// 免得同一个值占两个寄存器跨环（[`Func::unify_entry_args`]）
    arg_redirect: bool,
    /// `MLIRUNO_EXP_REMATPRED`：常量重做时，块的唯一前驱块尾装着它（之后没有调用）就直接用前驱那份（[`Func::remat`]）
    remat_pred: bool,
    /// `MLIRUNO_EXP_REGLIVE`：回边拷贝块并进前驱（[`Func::sink_edge_copies`]）判"目标寄存器活进另一个后继"时按寄存器做活跃分析
    /// （[`Func::regs_live_in_flow`]），不按值名回溯：分配后同一寄存器在不同路径上是不同名字的值，按名字回溯会把出循环之后才定义的值
    /// 算成活进出口块（ryu format64 的两个写数字环：回边与出口两边是同样的两条拷贝，却因此留着回边块 + 跳转）
    reg_live: bool,
}

impl Exp {
    /// 读环境变量（建 pass 时调一次）
    pub(super) fn read() -> Self {
        let on = |name: &str| std::env::var_os(name).is_some();
        Self {
            cmp_narrow: on("MLIRUNO_EXP_CMPNARROW"),
            tail_dup_ret: on("MLIRUNO_EXP_TAILDUP"),
            arg_redirect: on("MLIRUNO_EXP_ARGREDIR"),
            remat_pred: on("MLIRUNO_EXP_REMATPRED"),
            reg_live: on("MLIRUNO_EXP_REGLIVE"),
        }
    }
}

/// 判“调用之后”用的整函数事实（见 [`Func::call_facts`]）
struct CallFacts {
    /// 含调用的块
    with_call: IdSet<BlockId>,
    /// 所在块里自己或后面还有调用的 op
    then_call: BTreeSet<OpId>,
    /// 含调用的循环里的块（[`Func::call_loops`]）
    hot: BTreeSet<BlockId>,
}

/// 一个定义的“调用之后”（[`Func::after_call`] 逐块问）。两张集合只看定义所在的块：同一块里接连的定义（提到一处的几千个
/// 常量）共用，不各走一遍
#[derive(Default)]
struct AfterCall {
    home: Option<BlockId>,
    /// 出了 `home` 就已经过调用：定义之后本块还有调用，或 `home` 在含调用的循环里（绕一圈回来经过调用）
    always: bool,
    /// 往回走过、路上没有调用的块（答案为否）
    clean: IdSet<BlockId>,
    /// 往回走到了调用的路上的块（答案为是）
    crossed: IdSet<BlockId>,
}

impl CallFacts {
    /// `a` 换成定义 `d`（在块 `home` 里）的“调用之后”
    fn after(&self, a: &mut AfterCall, d: OpId, home: Option<BlockId>) {
        if a.home != home {
            *a = AfterCall { home, ..AfterCall::default() };
        }
        a.always = self.then_call.contains(&d) || home.is_some_and(|h| self.hot.contains(&h));
    }
}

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
    exp: Exp,
}

impl<'s, 'a, 'i, I: Isa> Func<'s, 'a, 'i, I> {
    fn new(ssa: &'s mut SsaCfg<'a>, dialects: &'s Dialects, region: RegionId, isa: &'i I, branches: &'i BranchTable, exp: Exp) -> Self {
        let regs = isa.regs(false);
        let h_ty = ssa.interners().legacy_ty(&phys(isa, &regs, RegClass::Int, regs.sp));
        let sp1 = ssa.forward(h_ty);
        Self { cx: Cx { ssa, dialects }, isa, branches, region, sp1, used: 0, ra_loads: Vec::new(), ra_slot: None, tail_ok: false, ra_store: None, exp }
    }

    /// 收尾时接回准备时的状态
    fn resume(ssa: &'s mut SsaCfg<'a>, dialects: &'s Dialects, isa: &'i I, branches: &'i BranchTable, p: Parked) -> Self {
        let Parked { region, sp1, used, ra_loads, ra_slot, tail_ok, ra_store, exp } = p;
        Self { cx: Cx { ssa, dialects }, isa, branches, region, sp1, used, ra_loads, ra_slot, tail_ok, ra_store, exp }
    }

    fn ssa(&self) -> &SsaCfg<'a> {
        self.cx.ssa
    }

    /// 准备：到 [`Prog`] 建好为止（改本函数的 SSA）；交出不借 SSA 的状态和分配的输入
    fn prepare(mut self, algorithm: Algorithm) -> Result<(Parked, Job), String> {
        self.drop_unreachable();
        self.uniform_args();
        if self.exp.cmp_narrow {
            for o in self.ops() {
                if self.ssa().op(o).exists() {
                    self.isa.narrow_ext_cmp(&mut self.cx, o);
                }
            }
        }
        self.iv_merge();
        self.iv_rebase();
        self.sink_edge_args();
        if self.exp.arg_redirect {
            self.unify_entry_args();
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
            let h_ty = self.cx.ssa.interners().legacy_ty(&phys(self.isa, &regs, RegClass::Int, regs.fp));
            let fp = self.cx.ssa.forward(h_ty);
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
        self.sink_into_edges();
        self.remat_edge_consts();
        self.remat_fixed_copies();
        self.sink_call_arg_copies();
        let regs = self.isa.regs_in(self.ssa(), self.region, fp.is_none());
        let prog = Prog::new(self.ssa(), self.region, self.isa, &regs, self.branches)?;
        let opts = RegallocOptions { validate_ssa: cfg!(debug_assertions), algorithm };
        let env = regs.env::<I>(&self.isa.tuples());
        let retry = self.isa.addr_scratch().map(|(c, n, limit)| (regs.without(c, n).env::<I>(&self.isa.tuples()), limit, self.used));
        let Self { region, sp1, used, ra_loads, ra_slot, tail_ok, ra_store, exp, .. } = self;
        Ok((Parked { region, sp1, used, ra_loads, ra_slot, tail_ok, ra_store, exp }, Job { regs, entry, sp_in, frame, fp, prog, env, opts, retry }))
    }

    /// 收尾：按分配结果 `out` 改写、建帧
    fn finish(mut self, job: Job, out: Output) -> Result<(), String> {
        let Job { regs, entry, sp_in, frame, fp, prog, env, .. } = job;
        // 有多个单位的类（aarch64 的浮点 / SIMD，16 字节）溢出进栈时溢出区按 16 字节对齐：unoalloc 把这种槽对齐到它的单位数，
        // 区的起点也对齐，`str q` / `ldr q` 才能直接以 sp 为基址（否则偏移不是 16 的倍数，先算地址），分配后删多余存回也认得
        let wide_spill = out.edits.iter().any(|(_, e)| {
            let unoalloc::Edit::Move { from, to } = e;
            let wide = |a: &unoalloc::Allocation| a.as_reg().is_some_and(|r| env.spillslot_size(r.class()) > 1);
            (from.is_stack() && wide(to)) || (to.is_stack() && wide(from))
        });
        if wide_spill {
            self.used = (self.used + 15) / 16 * 16;
        }
        let slots = self.used;
        // 栈上出参区（帧底起 `slots` 字节：调用时栈上的实参、返回地址槽；溢出槽在它之上）记在函数 op 上，给分配后删死写用：
        // 调用只读这一段，溢出槽 / 帧对象照常判（同 LLVM 出参区与溢出槽是不同的帧对象）。删死写读完即删
        self.used += 8 * out.num_spillslots as i64;
        let in_regs = self.spill_regs(&prog, &out, &regs, &env)?;
        let mut saved = self.rewrite(&prog, &out, &regs, slots, &in_regs, &env)?;
        self.merge_tuple_inputs(&prog, &env);
        if let Some(class) = self.isa.spill_class() {
            saved.extend(in_regs.values().filter(|&&n| regs.is_callee(class, n)).map(|&n| (class, n)));
        }
        // 先挑"丢弃"：跳转实参也算使用，删实参之后就看不出来了
        self.sink(&prog, &regs);
        self.drop_args(&prog)?;
        self.drop_self_copies();
        self.drop_ra_save(&regs, entry);

        // 帧：溢出槽 + 被调用者保存寄存器 + 调用方的帧指针 + 帧对象
        // 出参区 [0, slots) 与保存区（被调用者保存寄存器、帧指针：从这里往上）记在函数 op 上给分配后删死写用：调用 / 陷入只读
        // 这两段（展开器经调用帧信息读保存区；同 LLVM 被调用者保存寄存器的保存槽是固定帧对象、从不删），溢出槽照常判
        if let Some(f) = self.ssa().region(self.region).parent() {
            let a = mlircontext::NamedAttr { name: super::machine::OUTGOING_ARGS.into(), value: Some(mlircontext::Attribute::dense_array(64, &[slots, self.used])) };
            self.cx.ssa.op_mut(f).edit_attrs(|o, itn| o.set_attr(itn, a));
        }
        let mut saves: Vec<(RegClass, u8, i64)> = Vec::new();
        for (class, n) in saved {
            saves.push((class, n, self.new_slot()));
        }
        // 调用时 sp 须 16 字节对齐；进入时已压了 `pushed` 字节（不调用、也没有帧内容时不动 sp）
        let pushed = self.isa.entry_pushed();
        let calls = self.ops().into_iter().any(|o| self.isa.roles().is_call(self.ssa(), o));
        let frame_size = |used| if pushed != 0 && used + frame == 0 && !calls { 0 } else { (used + frame + pushed + 15) / 16 * 16 - pushed };
        // 叶函数（不调用）不建帧指针（同 LLVM；原试验开关 MLIRUNO_EXP_LEAFNOFP 转默认）：经帧指针的访存与地址（`[x29, #-k]`）改成相对
        // 序言之后的 sp（`[sp, #n - k]`），不存、不设、不恢复 x29；经帧指针的每个用处都能改写才做（函数体里不改 sp）。
        // libm log1p / exp / atan 每次调用省 str x29 / add x29 / ldr x29 三条
        let mut fp_uses: Vec<OpId> = match fp {
            Some(fp) if !calls => self.ssa().value(fp).uses().iter().map(|u| u.op).collect(),
            _ => Vec::new(),
        };
        fp_uses.dedup();
        let sp1_at = self.sp1;
        let drop_fp = match fp {
            Some(fp) if !calls => {
                let n0 = frame_size(self.used);
                fp_uses.iter().all(|&u| self.isa.rebase(&mut self.cx, u, fp, sp1_at, n0, false))
            }
            _ => false,
        };
        let fp_slot = if drop_fp { None } else { fp.map(|_| self.new_slot()) };
        let n = frame_size(self.used);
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
                    // 同类、相邻槽的成对存（通用寄存器 `stp x`；浮点 `stp d`，由目标的 store_pair 认，认不了就两条）
                    Some(&(c2, r2, slot2)) if c2 == class && slot2 == slot + 8 => {
                        let v2 = self.live_in(&regs, entry, class, r2);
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
                // 返回地址的槽紧挨在帧指针槽前面时两者成对存（同 LLVM 序言 `stp x29, x30`）：返回地址那条存是
                // save_return_address 先放在入口块开头的，建帧后排在 `add x29` 之后，隔开了配不上对（json 里每次调用多一条）
                let ra_pair = match (self.ra_store, self.ra_slot) {
                    (Some(st), Some(ra)) if ra + 8 == slot && self.ssa().op(st).exists() => self.isa.roles().stored_value(self.ssa(), st).map(|v| (st, ra, v)),
                    _ => None,
                };
                match ra_pair {
                    Some((st, ra, v)) => {
                        self.cx.ssa.op_mut(st).erase();
                        self.ra_store = None;
                        self.isa.store_pair(&mut self.cx, &mut c, v, fp_in, sp1, ra);
                    }
                    None => self.isa.store(&mut self.cx, &mut c, fp_in, sp1, slot),
                }
                let new = self.isa.add_const(&mut self.cx, &mut c, sp1, n, regs.fp);
                self.cx.ssa.value_mut(fp).define(new);
            }
            // 调用帧信息（序言之后）：CFA = 序言之后的 sp + 帧大小 + 进入时已压的字节；各寄存器存放处相对 CFA
            let cfa = n + pushed;
            let mut at: Vec<(RegClass, u8, i64)> = saves.iter().map(|&(class, r, slot)| (class, r, slot - cfa)).collect();
            at.extend(fp_slot.map(|slot| (RegClass::Int, regs.fp, slot - cfa)));
            at.extend(regs.lr.zip(self.ra_slot).map(|(lr, slot)| (RegClass::Int, lr, slot - cfa)));
            self.isa.frame_info(&mut self.cx, &mut c, cfa, &at);
        }
        if drop_fp && let Some(fp) = fp {
            let sp1 = self.sp1;
            for &u in &fp_uses {
                let done = self.isa.rebase(&mut self.cx, u, fp, sp1, n, true);
                debug_assert!(done, "前面查过能改");
            }
            self.cx.ssa.value_mut(fp).define(sp1);
        }
        // 先删两端同一寄存器的拷贝：调用结果拷出再拷回返回寄存器（`bl; x0 ← x0; ret`）删掉后调用才紧挨着返回，认得出尾调用
        self.drop_self_copies();
        self.ret_fixups(&regs, n, &saves, fp_slot);
        self.sink_cold_edges();
        self.sink_edge_copies();
        self.thread_jumps();
        if self.exp.tail_dup_ret {
            self.tail_dup_ret();
        }
        Ok(())
    }

    /// 各自然循环的（头，块）：同一个头的每条回边各算一个（`Loop::latch_body`，循环识别与 llvm 层共用 [`loops`]）
    fn natural_loops(&self) -> Vec<(BlockId, BTreeSet<BlockId>)> {
        let Some(cfg) = Cfg::new(self.ssa(), self.region) else { return Vec::new() };
        let mut out = Vec::new();
        for l in loops(&cfg) {
            for &b in &l.latches {
                out.push((cfg.blocks[l.header], l.latch_body(&cfg, b).into_iter().map(|k| cfg.blocks[k]).collect()));
            }
        }
        out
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
        let loops: Vec<(BlockId, BTreeSet<BlockId>)> = self.natural_loops();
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
            let w = self.ssa().op(t).data().attr(self.ssa().interners(), crate::behaviors::WEIGHTS).and_then(|v| v.ints());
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
        // 没有边可挪（空函数进来 `natural_loops` 的支配树会 panic）
        if blocks.len() < 2 {
            return;
        }
        let index: IdMap<BlockId, usize> = blocks.iter().enumerate().map(|(k, &b)| (b, k)).collect();
        let at = |x: BlockId| index.get(&x).copied();
        let reg = |v: ValueId| self.isa.reg_of(&self.ssa().value(v).ty()).and_then(|(c, n)| Some((c, n?)));
        // 真的回边：去向是包含前驱的自然循环的头（排在前面的块不一定是循环头）
        let loops = self.natural_loops();
        let back = |x: BlockId, dest: BlockId| loops.iter().any(|(h, l)| *h == dest && l.contains(&x));
        let mut done: Vec<(Vec<OpId>, OpId, usize, BlockId, BlockId)> = Vec::new();
        // 各物理寄存器活进的块（头一次要用时算；挪动都在循环之后做，算好的一直有效）
        let mut live_by_reg: Option<BTreeMap<(RegClass, u8), BTreeSet<BlockId>>> = None;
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
            if !ok {
                continue;
            }
            let live = live_by_reg.get_or_insert_with(|| if self.exp.reg_live { self.regs_live_in_flow() } else { self.regs_live_in() });
            if others.iter().any(|&f| dsts.iter().any(|r| live.get(r).is_some_and(|s| s.contains(&f)))) {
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

    /// 各物理寄存器活进的块：分配到它的某个值在块入口活着（全函数一遍算好，原来每次查询都扫全函数、重算每个值）
    fn regs_live_in(&self) -> BTreeMap<(RegClass, u8), BTreeSet<BlockId>> {
        let reg = |v: ValueId| self.isa.reg_of(&self.ssa().value(v).ty()).and_then(|(c, n)| Some((c, n?)));
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        let mut vals: Vec<ValueId> = blocks.first().map(|&e| self.ssa().block(e).args().to_vec()).unwrap_or_default();
        for &x in &blocks {
            for o in self.ssa().block(x).ops() {
                vals.extend(self.ssa().op(o).results().iter().copied());
            }
        }
        let mut out: BTreeMap<(RegClass, u8), BTreeSet<BlockId>> = BTreeMap::new();
        for v in vals {
            if let Some(r) = reg(v) {
                out.entry(r).or_default().extend(self.live_in_blocks(v));
            }
        }
        out
    }

    /// 各物理寄存器活进的块，按寄存器做的活跃分析：块入口活着 = 从这里出发的某条路径上先读后写。调用不算写（只会多算活跃，
    /// 偏保守）
    fn regs_live_in_flow(&self) -> BTreeMap<(RegClass, u8), BTreeSet<BlockId>> {
        let reg = |v: ValueId| self.isa.reg_of(&self.ssa().value(v).ty()).and_then(|(c, n)| Some((c, n?)));
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        let index: IdMap<BlockId, usize> = blocks.iter().enumerate().map(|(k, &b)| (b, k)).collect();
        let n = blocks.len();
        // 先读后写的（gen）、写过的（kill）、后继
        let mut gen_: Vec<BTreeSet<(RegClass, u8)>> = vec![BTreeSet::new(); n];
        let mut kill: Vec<BTreeSet<(RegClass, u8)>> = vec![BTreeSet::new(); n];
        let mut succs: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (k, &b) in blocks.iter().enumerate() {
            for &a in self.ssa().block(b).args() {
                if let Some(r) = reg(a) {
                    kill[k].insert(r);
                }
            }
            for o in self.ssa().block(b).ops() {
                for &v in self.ssa().op(o).operands() {
                    if let Some(r) = reg(v)
                        && !kill[k].contains(&r)
                    {
                        gen_[k].insert(r);
                    }
                }
                for &v in self.ssa().op(o).results() {
                    if let Some(r) = reg(v) {
                        kill[k].insert(r);
                    }
                }
            }
            if let Some(t) = self.ssa().block(b).ops().last() {
                succs[k] = self.ssa().op(t).successors().iter().filter_map(|s| index.get(s).copied()).collect();
            }
        }
        let mut live = gen_.clone();
        let mut changed = true;
        while changed {
            changed = false;
            for k in (0..n).rev() {
                let mut inn = gen_[k].clone();
                for &s in &succs[k] {
                    inn.extend(live[s].iter().copied().filter(|r| !kill[k].contains(r)));
                }
                if inn != live[k] {
                    live[k] = inn;
                    changed = true;
                }
            }
        }
        let mut out: BTreeMap<(RegClass, u8), BTreeSet<BlockId>> = BTreeMap::new();
        for (k, rs) in live.iter().enumerate() {
            for &r in rs {
                out.entry(r).or_default().insert(blocks[k]);
            }
        }
        out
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

    /// 分配前把只作跳转实参的简单定义（加减立即数、拷贝、常量）挪到终结符之前（同 LLVM MachineScheduler 的 CopyConstrain
    /// "local src" 情形：复制源的定义排到复制目的其余用处之后；原试验开关 MLIRUNO_EXP_EDGESINK / EDGESINK2，照 LLVM 转默认）：调度常把它放在对应块参数最后一次使用之前
    /// （如循环里 `p' = p + 8` 先算、`str [p]` 后用），两者活跃区间重叠，unoalloc 合并不了块参数与实参，回边上多一块拷贝。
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
                    // 挪过的区间里有读改写同一个操作数的 op（如后变址存回基址）时不挪：定义的操作数活过它，分配器只好先拷一份
                    let ins = self.ssa().op(d).operands().to_vec();
                    let blockers: Vec<OpId> = ops[at + 1..ops.len() - 1].iter().copied().filter(|&o| roles.tied_defs(self.ssa(), o).iter().any(|&(_, k)| self.ssa().op(o).operands().get(k).is_some_and(|x| ins.contains(x)))).collect();
                    if !blockers.is_empty() {
                        // 恰一条后变址改写了 d 的基址：d 挪到终结符前、改以写回后的基址为基址（常量减去增量）
                        let [o] = blockers[..] else { continue };
                        let Some(inc) = self.isa.post_inc(self.ssa(), o) else { continue };
                        let Some((base, _)) = self.isa.imm_offset(self.ssa(), d) else { continue };
                        let Some(&(ri, _)) = roles.tied_defs(self.ssa(), o).iter().find(|&&(_, k)| self.ssa().op(o).operands().get(k) == Some(&base)) else { continue };
                        let nb = self.ssa().op(o).result(ri);
                        let mut c = Cursor { at: At::Before(t) };
                        let Some(nv) = self.isa.readd(&mut self.cx, &mut c, d, nb, -inc) else { continue };
                        self.cx.ssa.value_mut(v).replace_all_uses(nv);
                        self.cx.ssa.op_mut(d).erase();
                        continue;
                    }
                    self.cx.ssa.op_mut(d).move_to(At::Before(t));
                }
            }
        }
    }

    /// 拆边之后，只给一条边当实参的简单定义（加减立即数、拷贝、常量）挪进那条边的边块（只有一个前驱、只有一条跳转）
    /// （同 LLVM MachineSink 把只在一个后继里用的定义沉下去）：否则定义的操作数（如循环头的块参数 `p`）沿别的出边还活着，
    /// 与结果 `p - 8` 重叠，回边上多一次拷贝。kern quicksort 插入排序环：`sub x9, x7, #8` 在比较前算好，出口块
    /// `str x3, [x7]` 还用旧指针，回边每圈 `add x7, x9, #0`（cg-r22 2.34M 条）；沉到回边块里，那里 `x7` 到此为止，
    /// 直接 `sub x7, x7, #8`。[`Self::sink_edge_args`] 只能在本块里挪，管不到另一条出边上的活跃
    fn sink_into_edges(&mut self) {
        let roles = self.isa.roles();
        for e in self.ssa().region(self.region).blocks().to_vec() {
            let ops: Vec<OpId> = self.ssa().block(e).ops().collect();
            let [j] = ops[..] else { continue };
            let [pu] = self.ssa().block(e).preds()[..] else { continue };
            let Some(d_block) = self.ssa().op(pu.op).parent_block() else { continue };
            if d_block == e || self.ssa().op(j).successors().len() != 1 {
                continue;
            }
            let Some(args) = self.branches.operands(self.ssa(), j, 0) else { continue };
            let block_ops: Vec<OpId> = self.ssa().block(d_block).ops().collect();
            for v in args {
                let Some(d) = self.ssa().value(v).defining_op() else { continue };
                let Some(at) = block_ops.iter().position(|&o| o == d) else { continue };
                let simple = roles.adds_const(self.ssa(), d) || roles.copy_src(self.ssa(), d).is_some() || roles.remat(self.ssa(), d);
                // 不简单的纯运算（不访存、不是调用、结果是虚拟寄存器）：同 LLVM MachineSink / CodeGenPrepare 把 select 的操作数沉进
                // 分支。riscv 的 select 展开成菱形，两边的值都在比较前算好、都活到跳转处，彼此冲突，汇合值的寄存器只能给一个，
                // 另一个算到别处再拷（kern::ops::branchy `mul x10, x10, x6` 后落空块 `mv x15, x10`）；沉进落空块后那条路上
                // 另一个已死，直接写汇合值的寄存器
                let pure = !simple
                    && !roles.is_call(self.ssa(), d)
                    && self.ssa().op(d).regions().is_empty()
                    && self.cx.dialects.entry(self.ssa().op(d).data()).is_some_and(|r| r.traits.contains(&mlircontext::Traits::NO_MEMORY_EFFECT))
                    && self.ssa().op(d).results().iter().all(|&r| matches!(self.isa.reg_of(self.ssa().value(r).ty()), Some((_, None))));
                if !(simple || pure) || self.ssa().op(d).results().len() != 1 || !self.ssa().value(v).uses().iter().all(|u| u.op == j) {
                    continue;
                }
                // 操作数须是虚拟寄存器的值（物理寄存器可能在之后被改写），且之后没有读改写它的 op（后变址写回基址）
                let ins = self.ssa().op(d).operands().to_vec();
                if ins.iter().any(|&x| !matches!(self.isa.reg_of(self.ssa().value(x).ty()), Some((_, None)))) {
                    continue;
                }
                let tied = block_ops[at + 1..].iter().any(|&o| roles.tied_defs(self.ssa(), o).iter().any(|&(_, k)| self.ssa().op(o).operands().get(k).is_some_and(|x| ins.contains(x))));
                // 只在下沉真能消掉重叠时沉：某个操作数沿前驱的另一条出边还活着（quicksort 出口块还读旧指针）。否则沉下去只是
                // 让本来能删掉的空边块留下来，回边多一条 `b`（cg-r23 regstat：kern::ops 的计数环各多 8 条 `b`）
                let succs: Vec<BlockId> = block_ops.last().map(|&t| self.ssa().op(t).successors().to_vec()).unwrap_or_default();
                let live_elsewhere = ins.iter().any(|&x| succs.iter().any(|&s| s != e && self.live_into(x, s)));
                // 常量（没有操作数）照旧沉：只给这条边用，留在前驱里每次都要装（BTreeMap insert 查找环里每圈 `mov x1, #1`，
                // 只给出口边当实参，80f524389 之后沉不下去，cg-r24 多 2.4M 条）
                // 回边（目标排在前驱之前或就是它）上的常量不沉：边块会留下来，回边每圈多一条 `b`
                let order = self.ssa().region(self.region).blocks();
                let pos = |x: BlockId| order.iter().position(|&y| y == x);
                let back = self.ssa().op(j).successors().first().is_some_and(|&t| pos(t) <= pos(d_block));
                // 不简单的纯运算只沉进按布局落空进目标的边块（不添跳转；边块本来就在，如 select 的落空块）
                let falls = self.ssa().op(j).successors().first().is_some_and(|&t| pos(t).zip(pos(e)).is_some_and(|(a, b)| a == b + 1));
                let sink = if simple { live_elsewhere || (ins.is_empty() && !back) } else { falls };
                if tied || !sink {
                    continue;
                }
                self.cx.ssa.op_mut(d).move_to(At::Before(j));
            }
        }
    }

    /// 值 `x` 在块 `s` 入口活着：从 `s` 出发、不经 `x` 的定义块能走到它的某个用处（SSA：定义支配用处，回到定义块就是新的一圈）
    fn live_into(&self, x: ValueId, s: BlockId) -> bool {
        let def_block = match self.ssa().value(x).defining_op() {
            Some(d) => self.ssa().op(d).parent_block(),
            None => match self.ssa().value(x).def() {
                mlirformat::Def::Arg(b, _) => Some(b),
                _ => None,
            },
        };
        let users: IdSet<BlockId> = self.ssa().value(x).uses().iter().filter_map(|u| self.ssa().op(u.op).parent_block()).collect();
        let mut seen: IdSet<BlockId> = IdSet::default();
        let mut work = vec![s];
        while let Some(b) = work.pop() {
            if Some(b) == def_block || !seen.insert(b) {
                continue;
            }
            if users.contains(&b) {
                return true;
            }
            if let Some(t) = self.ssa().block(b).ops().last() {
                work.extend(self.ssa().op(t).successors().iter().copied());
            }
        }
        false
    }

    /// 入口块把参数（定死寄存器的入口块参数）拷进虚拟寄存器、两者跨调用活着时，参数在别处的用处（operand 寄存器可任意换的 op）
    /// 改用拷贝（`MLIRUNO_EXP_ARGREDIR`）：否则同一个值占两个寄存器跨环，参数那份在调用处溢出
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
            // 拷贝跨调用活着时不提示：提示定义在参数的寄存器（调用者保存）会让它在调用处被拆开、溢出，不如原样拷进别的寄存器；
            // 但参数别处的用处仍改用拷贝（`arg_redirect`），不然参数与拷贝是同一个值、各占一个寄存器跨环，参数那份在调用处溢出
            if !(self.crosses_call(r) || self.crosses_call(s)) {
                continue;
            }
            // 入口块里拷贝之前的用处不动（拷贝还没定义）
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
        // 活进哪些块：头一次要用时算一次（原来每个调用处都重算）
        let mut live_in: Option<BTreeSet<BlockId>> = None;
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
                    let live_here = start > 0 || live_in.get_or_insert_with(|| self.live_in_blocks(v)).contains(&b);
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
                // 分配后的值名不是严格 SSA：返回块里的 operand 用的是汇合处那个值的名字，前驱 `u` 自己在同一寄存器里定义的
                // （跳转前的拷贝，如 `x0 ← x10`）是另一个名字。复制件照原名读的话，`u` 里那条拷贝没人按名字用，会被当死拷贝删掉
                // （probe switch128：返回值丢了）。所以复制件读的寄存器在 `u` 里有定义时改读 `u` 里最后的那个
                let Some(ub) = self.ssa().op(j).parent_block() else { continue };
                let mut last: BTreeMap<(RegClass, u8), ValueId> = BTreeMap::new();
                for o in self.ssa().block(ub).ops().take_while(|&o| o != j).collect::<Vec<_>>() {
                    for &v in self.ssa().op(o).results() {
                        if let Some((c, Some(n))) = self.isa.reg_of(self.ssa().value(v).ty()) {
                            last.insert((c, n), v);
                        }
                    }
                }
                let mut map = Mapping::new();
                let mut made: BTreeSet<ValueId> = BTreeSet::new();
                for &o in &ops {
                    let c = self.cx.ssa.op_mut(o).clone_op(&mut map);
                    self.cx.ssa.op_mut(c).insert(At::Before(j));
                    for (k, v) in self.ssa().op(c).operands().to_vec().into_iter().enumerate() {
                        if made.contains(&v) {
                            continue;
                        }
                        if let Some((cl, Some(n))) = self.isa.reg_of(self.ssa().value(v).ty())
                            && let Some(&w) = last.get(&(cl, n))
                            && w != v
                            && self.ssa().value(w).ty_id() == self.ssa().value(v).ty_id()
                        {
                            self.cx.ssa.op_mut(c).set_operand(k, w);
                        }
                    }
                    for &v in self.ssa().op(c).results() {
                        made.insert(v);
                        if let Some((cl, Some(n))) = self.isa.reg_of(self.ssa().value(v).ty()) {
                            last.insert((cl, n), v);
                        }
                    }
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
        // 块的原序号（这里只删块、不插块，剩下的块相对次序不变）与删掉了没有：免得每次线性查块的位置
        let order = self.ssa().region(self.region).blocks().to_vec();
        let index: IdMap<BlockId, usize> = order.iter().enumerate().map(|(k, &b)| (b, k)).collect();
        let mut erased = vec![false; order.len()];
        // 要删的块：跳转当场删（它们不再是谁的前驱），块留到最后一起删，块表只重排一次
        let mut dead: Vec<BlockId> = Vec::new();
        for b in order.clone() {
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
                    let next = index.get(&b).and_then(|&k| (k + 1..order.len()).find(|&n| !erased[n])).map(|n| order[n]);
                    let taken = self.ssa().op(t).successors().get(1 - i).copied();
                    // 回边：`j` 的目标不在前驱块之后
                    let at = |x: BlockId| index.get(&x).copied();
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
                self.cx.ssa.op_mut(j).erase();
                dead.push(b);
                erased[index[&b]] = true;
            }
        }
        self.cx.ssa.erase_blocks(&dead);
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
            let k = roles.ra_operand(self.ssa(), r);
            self.cx.ssa.op_mut(r).set_operand(k, ra);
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
                let k = roles.ra_operand(self.ssa(), r);
                let target = self.ssa().op(r).operand(k);
                if self.isa.reg_of(self.ssa().value(target).ty()) != Some((RegClass::Int, Some(lr_reg))) {
                    let lr = self.isa.mv(&mut self.cx, &mut c, target, lr_reg);
                    self.cx.ssa.op_mut(r).set_operand(k, lr);
                }
            }
            let mut i = 0;
            while i < saves.len() {
                let (class, reg, slot) = saves[i];
                let ty = phys(self.isa, regs, class, reg);
                match saves.get(i + 1) {
                    Some(&(c2, r2, slot2)) if c2 == class && slot2 == slot + 8 => {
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
        let ssa = self.ssa();
        if !self.tail_ok || self.isa.roles().jumps_away(ssa, r) {
            return None;
        }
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
        let succs = |ssa: &SsaCfg<'_>, b: BlockId| -> Vec<BlockId> { ssa.block(b).ops().last().map(|t| ssa.op(t).successors().to_vec()).unwrap_or_default() };
        let mut preds: BTreeMap<BlockId, Vec<BlockId>> = BTreeMap::new();
        for &b in &blocks {
            for s in succs(self.ssa(), b) {
                preds.entry(s).or_default().push(b);
            }
        }
        let calls = self.call_facts(&blocks);
        let mut after = AfterCall::default();
        // 只装常量的 op：通用的（mov / movk 一类）与目标认的（[`Isa::remat_op`]：符号地址 adrp / add、浮点立即数、
        // 浮点常量池读等）
        let isa = self.isa;
        let cheap = |ssa: &SsaCfg<'_>, o: OpId| roles.remat(ssa, o) || isa.remat_op(ssa, o);
        // 只装常量、被别的 op 用到的值（链上中间那些只给下一个用，跟着链头走）
        let roots: Vec<OpId> = blocks
            .iter()
            .flat_map(|&b| self.ssa().block(b).ops().collect::<Vec<_>>())
            .filter(|&o| {
                cheap(self.ssa(), o) && self.ssa().op(o).results().len() == 1 && {
                    let v = self.ssa().op(o).result(0);
                    !self.ssa().value(v).uses().iter().any(|u| cheap(self.ssa(), u.op))
                }
            })
            .collect();
        let index: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        for d in roots {
            let v = self.ssa().op(d).result(0);
            let home = self.ssa().op(d).parent_block();
            // 链（至少两条）且有用处在含调用的循环里：不重做
            if self.ssa().op(d).operands().iter().any(|&x| self.ssa().value(x).defining_op().is_some_and(|p| cheap(self.ssa(), p)))
                && self.ssa().value(v).uses().iter().any(|u| self.ssa().op(u.op).parent_block().is_some_and(|b| calls.hot.contains(&b)))
            {
                continue;
            }
            // 各块块尾装着这个常量的值（`remat_pred`）：后继只有这一个前驱时直接接着用，不再重做
            // （deflate compress_inner 的越界检查 i - 1 < 0x8102、i < 0x8102 在相邻两块，各装一次 0x8102）
            // 这个常量的"调用之后"（[`Self::after_call`]）：调用在定义之前、定义到用处之间没有调用时不重做（原来按"能从函数里
            // 任何调用走到"判，环外提出去的常量——bench::main 的 % 44 魔数、表地址——被放回环里每圈重装）
            calls.after(&mut after, d, home);
            let mut ends: BTreeMap<BlockId, ValueId> = BTreeMap::new();
            // 改到哪块只动哪块里的用处，所以使用者取一次就够
            let users: BTreeSet<OpId> = self.ssa().value(v).uses().iter().map(|u| u.op).collect();
            for b in self.user_blocks(&users, &index) {
                // 块入口时 `v` 能不能直接用：本块（`d` 之后才有）或从不经过调用
                let mut cur = if Some(b) == home || self.after_call(&calls, &mut after, b) { None } else { Some(v) };
                if cur.is_none()
                    && self.exp.remat_pred
                    && Some(b) != home
                    && let Some([p]) = preds.get(&b).map(Vec::as_slice)
                    && let Some(&x) = ends.get(p)
                {
                    cur = Some(x);
                }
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
                if self.exp.remat_pred
                    && let Some(x) = cur
                {
                    ends.insert(b, x);
                }
            }
            if !self.ssa().value(v).has_uses() {
                self.erase_chain(d);
            }
        }
    }

    /// 含调用的循环里的块：与某个调用块互相可达，即含调用、有环的强连通分量（Tarjan，一遍走完；
    /// 原来从每个调用块各走两遍全图，调用多又不在环里的大函数是平方级的）
    fn call_loops(&self, blocks: &[BlockId]) -> BTreeSet<BlockId> {
        let roles = self.isa.roles();
        let ssa = self.ssa();
        let index: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        let succs: Vec<Vec<usize>> = blocks
            .iter()
            .map(|&b| ssa.block(b).ops().last().map(|t| ssa.op(t).successors().iter().filter_map(|s| index.get(s).copied()).collect()).unwrap_or_default())
            .collect();
        const NEW: usize = usize::MAX;
        let n = blocks.len();
        let (mut order, mut low, mut open) = (vec![NEW; n], vec![NEW; n], vec![false; n]);
        let (mut stack, mut next, mut hot) = (Vec::new(), 0, BTreeSet::new());
        for root in 0..n {
            if order[root] != NEW {
                continue;
            }
            // （块，下一个要看的后继）；不递归，块多时不占调用栈
            let mut walk = vec![(root, 0)];
            while let Some(&mut (b, ref mut k)) = walk.last_mut() {
                if *k == 0 {
                    (order[b], low[b], open[b]) = (next, next, true);
                    next += 1;
                    stack.push(b);
                }
                if let Some(&t) = succs[b].get(*k) {
                    *k += 1;
                    if order[t] == NEW {
                        walk.push((t, 0));
                    } else if open[t] {
                        low[b] = low[b].min(order[t]);
                    }
                    continue;
                }
                walk.pop();
                if let Some(&(p, _)) = walk.last() {
                    low[p] = low[p].min(low[b]);
                }
                if low[b] == order[b] {
                    let at = stack.iter().rposition(|&x| x == b).unwrap_or(0);
                    let group = stack.split_off(at);
                    for &x in &group {
                        open[x] = false;
                    }
                    let cyclic = group.len() > 1 || succs[b].contains(&b);
                    if cyclic && group.iter().any(|&x| ssa.block(blocks[x]).ops().any(|o| roles.is_call(ssa, o))) {
                        hot.extend(group.iter().map(|&x| blocks[x]));
                    }
                }
            }
        }
        hot
    }

    /// `users` 所在的块，按 `index`（块在函数里的次序）排：各重做只看这些块，不为每个定义扫一遍全函数
    fn user_blocks(&self, users: &BTreeSet<OpId>, index: &BTreeMap<BlockId, usize>) -> Vec<BlockId> {
        let at: BTreeMap<usize, BlockId> = users.iter().filter_map(|&u| self.ssa().op(u).parent_block()).filter_map(|b| Some((*index.get(&b)?, b))).collect();
        at.into_values().collect()
    }

    /// 可重算的值 `d`（结果）的重算链（定义次序，最后是 `d`）：每条都是常量（[`MachineOp::remat`]）或 [`Isa::remat_op`]，
    /// 读的值要么在链上，要么由 [`Isa::remat_op`] 担保（零寄存器）；至多四条（aarch64 的 64 位立即数 movz + 3 movk，同 LLVM
    /// `MOVi64imm` 整个可重新物化；再长的重算代价比读一次栈槽大）
    fn remat_chain(&self, d: OpId) -> Option<Vec<OpId>> {
        let roles = self.isa.roles();
        let ssa = self.ssa();
        let ok = |o: OpId| ssa.op(o).results().len() == 1 && (roles.remat(ssa, o) || self.isa.remat_op(ssa, o));
        if !ok(d) {
            return None;
        }
        let mut chain = vec![d];
        let mut i = 0;
        while i < chain.len() {
            let o = chain[i];
            i += 1;
            for &x in ssa.op(o).operands() {
                match ssa.value(x).defining_op() {
                    Some(p) if ok(p) => chain.push(p),
                    _ if self.isa.remat_op(ssa, o) => {}
                    _ => return None,
                }
            }
            if chain.len() > 4 {
                return None;
            }
        }
        // 链上各条的结果都放同一个编号的寄存器（[`Self::remat_into`]），所以得同一类：浮点常量池读的链上是整数的表地址，
        // 重算进 d0 会把表地址写进 x0，那里可能正放着别的值
        let class = |o: OpId| self.isa.reg_of(ssa.value(ssa.op(o).result(0)).ty()).map(|(c, _)| c);
        let want = class(d)?;
        if chain.iter().any(|&o| class(o) != Some(want)) {
            return None;
        }
        chain.reverse();
        Some(chain)
    }

    /// 在 `c` 处把可重算的 `d`（[`Self::remat_chain`]）重算进物理寄存器 `rd`，代替读栈槽；链上各条的结果都放 `rd`
    fn remat_into(&mut self, c: &mut Cursor, d: OpId, rd: u8) -> Option<ValueId> {
        let chain = self.remat_chain(d)?;
        let mut map = Mapping::default();
        let mut last = None;
        for o in chain {
            let r = self.ssa().op(o).result(0);
            let ty = self.isa.assign(self.ssa().value(r).ty(), rd);
            let x = self.cx.ssa.op_mut(o).clone_op(&mut map);
            self.cx.ssa.op_mut(x).insert(c.at);
            if let At::Start(_) | At::After(_) = c.at {
                c.at = At::After(x);
            }
            let nr = self.ssa().op(x).result(0);
            let t = self.ssa().interners().legacy_ty(&ty);
            self.cx.ssa.value_mut(nr).set_ty(t);
            map.map_value(r, nr);
            last = Some(nr);
        }
        last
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
            Some(&first) => self.ssa().op(first).operand(roles.ra_operand(self.ssa(), first)),
            // 不返回的函数（以 `panic_fmt` 之类结尾）：展开时也要从栈上找到返回地址（否则展开器读到的返回地址寄存器是本函数里
            // 调用的返回点，在这一帧上原地转圈），出调用帧信息时照样存，只是不用读回
            None if self.isa.unwind_info() => self.live_in(regs, entry, RegClass::Int, lr),
            None => return,
        };
        if self.isa.reg_of(self.ssa().value(ra).ty()) != Some((RegClass::Int, Some(lr))) || rets.iter().any(|&r| self.ssa().op(r).operand(roles.ra_operand(self.ssa(), r)) != ra) {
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
            let k = roles.ra_operand(self.ssa(), r);
            self.cx.ssa.op_mut(r).set_operand(k, v);
            if let Some(d) = self.ssa().value(v).defining_op() {
                self.ra_loads.push(d);
            }
        }
    }

    /// 不含调用的循环（同一个头的回边合并）：（块，唯一进入前驱——它只跳循环头时才有）；外层在前（一个块取包含它的最大的那个）
    fn quiet_loops(&self) -> Vec<(BTreeSet<BlockId>, Option<BlockId>)> {
        let roles = self.isa.roles();
        let mut by_head: BTreeMap<BlockId, BTreeSet<BlockId>> = BTreeMap::new();
        for (h, l) in self.natural_loops() {
            by_head.entry(h).or_default().extend(l);
        }
        let mut quiet = Vec::new();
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
        quiet.sort_by_key(|(l, _)| core::cmp::Reverse(l.len()));
        quiet
    }

    /// 栈上地址重做：`fp + 常量`（[`MachineOp::adds_const`]）在每个用到它的块里、第一个用处前面重算一次，
    /// 不从入口一直活到各处（否则占寄存器、压力大时进溢出槽，每次调用都要先存后取）。帧指针跨调用不变
    fn remat_frame_addrs(&mut self, fp: ValueId) {
        let roles = self.isa.roles();
        let quiet = self.quiet_loops();
        let index: BTreeMap<BlockId, usize> = self.ssa().region(self.region).blocks().iter().enumerate().map(|(i, &b)| (b, i)).collect();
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
            // 不含调用的循环里的用处：在循环的唯一进入前驱末尾算一份，环里都读它，不每圈重算（同 LLVM MachineLICM 把栈地址
            // 提到环外；帧指针一直活着。kern::ops::bsearch 外层环每圈的 `sub x9, x29, #0x1000`，LLVM 环外一次 `mov x13, sp`）
            let home = self.ssa().op(d).parent_block();
            let mut skip: BTreeSet<BlockId> = BTreeSet::new();
            for (l, pre) in &quiet {
                if home.is_some_and(|h| l.contains(&h)) || l.iter().all(|b| skip.contains(b)) {
                    continue;
                }
                let in_loop: Vec<OpId> = users.iter().copied().filter(|&u| self.ssa().op(u).parent_block().is_some_and(|b| l.contains(&b))).collect();
                let (false, Some(p)) = (in_loop.is_empty(), *pre) else { continue };
                let Some(t) = self.ssa().block(p).ops().last() else { continue };
                skip.extend(l.iter().copied());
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
            for b in self.user_blocks(&users, &index) {
                if skip.contains(&b) {
                    continue;
                }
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
        let defs: Vec<OpId> = blocks
            .iter()
            .flat_map(|&b| self.ssa().block(b).ops().collect::<Vec<_>>())
            .filter(|&o| {
                let op = self.ssa().op(o);
                roles.adds_const(self.ssa(), o) && op.results().len() == 1 && op.operands().len() == 1 && Some(op.operands()[0]) != fp
            })
            .collect();
        // 调用之后的用处若在不含调用的循环里，在循环前置块算一次、环里都读它
        // （同 LLVM 环外算一次；原试验开关 REMATLOOP 转默认：quicksort 划分环每圈 `add x1, x24, #8`）
        let quiet = self.quiet_loops();
        let calls = self.call_facts(&blocks);
        let mut after = AfterCall::default();
        let index: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        // 基址活出哪些块，按基址记住。重算只插在基址本来就活着的地方，不改变它；某个值少了用处（它的使用者改用副本、
        // 或以它为基址的定义删了）时作废它那一项
        let mut lives: BTreeMap<ValueId, Rc<BTreeSet<BlockId>>> = BTreeMap::new();
        for d in defs {
            let v = self.ssa().op(d).result(0);
            let base = self.ssa().op(d).operands()[0];
            let home = self.ssa().op(d).parent_block();
            let users: BTreeSet<OpId> = self.ssa().value(v).uses().iter().map(|u| u.op).collect();
            if users.iter().all(|&u| self.ssa().op(u).parent_block() == home) {
                continue;
            }
            // 这个定义的"调用之后"，同常量重做口径
            calls.after(&mut after, d, home);
            let live_out = match lives.get(&base) {
                Some(l) => l.clone(),
                None => {
                    let l = Rc::new(self.live_out(base));
                    lives.insert(base, l.clone());
                    l
                }
            };
            lives.remove(&v);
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
                if !self.after_call(&calls, &mut after, p) && !self.ssa().block(p).ops().any(|o| roles.is_call(self.ssa(), o)) {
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
            for b in self.user_blocks(&users, &index) {
                if Some(b) == home || skip.contains(&b) {
                    continue;
                }
                let ops: Vec<OpId> = self.ssa().block(b).ops().collect();
                // 块入口是否已过调用；当前可用的副本
                let mut crossed = self.after_call(&calls, &mut after, b);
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
                lives.remove(&base);
            }
        }
    }

    /// 判“调用之后”用的整函数事实。重做（[`Self::remat`]、[`Self::remat_offsets`]）只插、只删不是调用也不是块尾的 op，
    /// 这几样在它们的循环里不变
    fn call_facts(&self, blocks: &[BlockId]) -> CallFacts {
        let roles = self.isa.roles();
        let ssa = self.ssa();
        let mut r = CallFacts { with_call: IdSet::default(), then_call: BTreeSet::new(), hot: self.call_loops(blocks) };
        for &b in blocks {
            let ops: Vec<OpId> = ssa.block(b).ops().collect();
            let Some(last) = ops.iter().rposition(|&o| roles.is_call(ssa, o)) else { continue };
            r.with_call.insert(b);
            r.then_call.extend(ops[..=last].iter().copied());
        }
        r
    }

    /// 块 `b` 的入口是不是在定义的"调用之后"：从定义往后、先经过一个调用（它所在块里它之后的调用，或从那里能走到的含调用的块）
    /// 再走到 `b`。调用在定义之前、定义到用处之间没有调用时，用处不算调用之后（1a1a634a0 起常量重做按这个判；remat_offsets 同口径）。
    ///
    /// `b` 要由定义所在的块支配（用处所在的块、用处所在循环的唯一进入前驱都是）：这时从 `b` 往回、不越过定义所在的块能走到的块，
    /// 都从定义走得到，所以其中有调用就是；再往前绕的情形只剩回到定义所在的块，即 [`AfterCall::always`]。
    /// 走过的块两种答案都记下，同一个定义的下一个用处走到它们就停：很多用处共用一段长路、调用在路的开头时，只记“否”
    /// 会让每个用处都重走一遍。
    /// 只走定义到用处这一段、遇到调用就停：原来为每个定义（后来为每个有定义的块）求出整张集合，块多时是平方级的
    fn after_call(&self, calls: &CallFacts, a: &mut AfterCall, b: BlockId) -> bool {
        if a.always || Some(b) == a.home {
            return a.always && (Some(b) != a.home || calls.hot.contains(&b));
        }
        let ssa = self.ssa();
        let preds = |b: BlockId| ssa.block(b).preds().iter().filter_map(|p| ssa.op(p.op).parent_block()).collect::<Vec<_>>();
        if a.crossed.contains(&b) {
            return true;
        }
        // 走过的块 → 从它往 `b` 去的下一块
        let mut next: IdMap<BlockId, BlockId> = IdMap::default();
        let mut work: Vec<(BlockId, BlockId)> = preds(b).into_iter().map(|p| (p, b)).collect();
        while let Some((p, to)) = work.pop() {
            if Some(p) == a.home || a.clean.contains(&p) || next.contains_key(&p) {
                continue;
            }
            if calls.with_call.contains(&p) || a.crossed.contains(&p) {
                let mut q = to;
                while a.crossed.insert(q) && q != b {
                    q = next[&q];
                }
                return true;
            }
            next.insert(p, to);
            work.extend(preds(p).into_iter().map(|q| (q, p)));
        }
        a.clean.extend(next.into_keys());
        false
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
    /// 照 LLVM RegisterCoalescer 的 `reMaterializeDef`（笔记 ~/.cache/mliruno-share/llvm-study/backend-coalescer.md）：跳转实参
    /// 是只装常量的值（[`MachineOp::remat`]）、而这个值另有别的用处时，在这条边的跳转前单独重装一份给它。共用的常量和
    /// 各个块参数都重叠，分配器合并不了，只能在边上从常量寄存器逐个拷（kern::ops::bounds 16 个向量累加器的初值
    /// `fmov dN, d0`、matmul4 展开的初始化各出口 136 条 `fmov sN, s16`，LLVM 是每处 `movi`）；独用的那份定义紧挨跳转，
    /// 和块参数不重叠，合进同一个寄存器，重装就是装进块参数的寄存器。在拆关键边之后做：带实参的边都已只有一个去向
    fn remat_edge_consts(&mut self) {
        let roles = self.isa.roles();
        for b in self.ssa().region(self.region).blocks().to_vec() {
            let Some(t) = self.ssa().block(b).ops().last() else { continue };
            let n = self.ssa().op(t).successors().len();
            for k in 0..n {
                let Some(args) = self.branches.operands(self.ssa(), t, k) else { continue };
                let mut new = args.clone();
                let mut changed = false;
                for (i, &v) in args.iter().enumerate() {
                    let Some(d) = self.ssa().value(v).defining_op() else { continue };
                    // 只重装一条就装得出的（没有 operand；同 LLVM 只在重算"和搬运一样便宜"时做）：`movz`+`fmov` 这类链重装
                    // 每条边要两条以上，比原来一条搬运还多
                    // （operand 只读零寄存器——入口块参数——的也算一条，如 `fmov s, wzr`）
                    let single = self.ssa().op(d).operands().iter().all(|&x| self.ssa().value(x).defining_op().is_none());
                    let cheap = roles.remat(self.ssa(), d) || self.isa.remat_op(self.ssa(), d);
                    if !cheap || !single || self.ssa().value(v).uses().len() < 2 {
                        continue;
                    }
                    new[i] = self.remat_before(d, t);
                    changed = true;
                }
                if changed {
                    self.branches.set_operands(&mut self.cx.ssa, t, k, new);
                }
            }
        }
        // 重装之后原来的常量可能没人用了：删掉（链从尾往头删）
        for b in self.ssa().region(self.region).blocks().to_vec() {
            for o in self.ssa().block(b).ops().collect::<Vec<_>>().into_iter().rev() {
                if (roles.remat(self.ssa(), o) || self.isa.remat_op(self.ssa(), o)) && self.ssa().op(o).results().iter().all(|&r| !self.ssa().value(r).has_uses()) {
                    self.cx.ssa.op_mut(o).erase();
                }
            }
        }
    }

    /// 拷进固定寄存器（调用实参、返回值）的值是一条装得出、另有别的用处的常量时，在这条拷贝前单独重装一份给它（同
    /// [`Self::remat_edge_consts`]，照 LLVM reMaterializeDef）：重装的那份只给这条拷贝用，拷贝提示（`copy_hints`）让它直接
    /// 分到那个固定寄存器、拷贝两端相同被删掉。serde_json Value::serialize 调 reserve 前 `mov x30, #1; add x2, x30, #0;
    /// add x3, x30, #0; add x4, x30, #0`，LLVM 是三条 `mov #1` 直接装进实参寄存器
    fn remat_fixed_copies(&mut self) {
        let roles = self.isa.roles();
        for b in self.ssa().region(self.region).blocks().to_vec() {
            for c in self.ssa().block(b).ops().collect::<Vec<_>>() {
                let Some(s) = roles.copy_src(self.ssa(), c) else { continue };
                let [r] = self.ssa().op(c).results() else { continue };
                let (st, rt) = (self.ssa().value(s).ty(), self.ssa().value(*r).ty());
                // 虚拟寄存器拷进同类的固定寄存器
                if !matches!((self.isa.reg_of(st), self.isa.reg_of(rt)), (Some((a, None)), Some((b2, Some(_)))) if a == b2) {
                    continue;
                }
                let Some(d) = self.ssa().value(s).defining_op() else { continue };
                let single = self.ssa().op(d).operands().iter().all(|&x| self.ssa().value(x).defining_op().is_none());
                let cheap = roles.remat(self.ssa(), d) || self.isa.remat_op(self.ssa(), d);
                if !cheap || !single || self.ssa().value(s).uses().len() < 2 {
                    continue;
                }
                let Some(i) = self.ssa().op(c).operands().iter().position(|&x| x == s) else { continue };
                let x = self.remat_before(d, c);
                self.cx.ssa.op_mut(c).set_operand(i, x);
            }
        }
        // 两地址 op（结果与某个 operand 绑定，如 aarch64 `ins v.s[0], w`）绑定的 operand 是装得出、另有别的用处的常量时，同样就地
        // 重装一份给它（同 LLVM TwoAddressInstruction 对可重装定义的处理）：否则绑定要求先拷一份，kern::ops::mul32 四个累加器
        // `movi v4.4s, #1` 后各 `mov v21.16b, v4.16b; mov v21.s[0], w8`，LLVM 是各自 `movi v21.4s, #1` 再 ins
        for b in self.ssa().region(self.region).blocks().to_vec() {
            let ops: Vec<OpId> = self.ssa().block(b).ops().collect();
            for (at, &o) in ops.iter().enumerate() {
                for (_, k) in roles.tied_defs(self.ssa(), o) {
                    let Some(&s) = self.ssa().op(o).operands().get(k) else { continue };
                    if !matches!(self.isa.reg_of(self.ssa().value(s).ty()), Some((_, None))) {
                        continue;
                    }
                    let Some(d) = self.ssa().value(s).defining_op() else { continue };
                    let single = self.ssa().op(d).operands().iter().all(|&x| self.ssa().value(x).defining_op().is_none());
                    let cheap = roles.remat(self.ssa(), d) || self.isa.remat_op(self.ssa(), d);
                    // 这里之后还要用（别的块里、或本块里在它之后）才需要拷贝；是最后一次用就不必重装
                    let later = self.ssa().value(s).uses().iter().any(|u| u.op != o && ops.iter().position(|&x| x == u.op).is_none_or(|j| j > at));
                    if !cheap || !single || !later {
                        continue;
                    }
                    let x = self.remat_before(d, o);
                    self.cx.ssa.op_mut(o).set_operand(k, x);
                }
            }
        }
        // 没人用了的原常量删掉
        for b in self.ssa().region(self.region).blocks().to_vec() {
            for o in self.ssa().block(b).ops().collect::<Vec<_>>().into_iter().rev() {
                if (roles.remat(self.ssa(), o) || self.isa.remat_op(self.ssa(), o)) && self.ssa().op(o).results().iter().all(|&r| !self.ssa().value(r).has_uses()) {
                    self.cx.ssa.op_mut(o).erase();
                }
            }
        }
    }

    /// 调用的实参拷贝（虚拟寄存器拷进固定寄存器、只给这次调用用）挪到紧挨调用之前（同 LLVM：实参的 CopyToReg 粘在调用上）。
    /// 原来调度会把它放在源值别的用处之前：`sub x3, x29, #0x308; add x1, x3, #0; str x2, [x3]; …; bl`——拷贝之后源值还活着，
    /// 和那个固定寄存器重叠，分配器只好另给一个寄存器再拷；挪到调用前，拷贝就是源值最后一次用，源值能直接分到实参寄存器
    /// （拷贝提示），拷贝两端相同被删掉（serde_json Value::deserialize 调用前的拷贝 139 条里约三成是这种）。
    /// 拷贝和调用之间有读写同一个物理寄存器的 op 时不挪
    fn sink_call_arg_copies(&mut self) {
        let roles = self.isa.roles();
        for b in self.ssa().region(self.region).blocks().to_vec() {
            let ops: Vec<OpId> = self.ssa().block(b).ops().collect();
            for (ci, &call) in ops.iter().enumerate() {
                if !roles.is_call(self.ssa(), call) {
                    continue;
                }
                for x in self.ssa().op(call).operands().to_vec() {
                    let Some(c) = self.ssa().value(x).defining_op() else { continue };
                    // 源是虚拟寄存器（物理寄存器的源可能在中间被改写）
                    let Some(src) = roles.copy_src(self.ssa(), c) else { continue };
                    if self.ssa().value(x).uses().len() != 1 || !matches!(self.isa.reg_of(self.ssa().value(src).ty()), Some((_, None))) {
                        continue;
                    }
                    let Some(ki) = ops[..ci].iter().position(|&o| o == c) else { continue };
                    let Some((_, Some(n))) = self.isa.reg_of(self.ssa().value(x).ty()) else { continue };
                    let class = self.isa.reg_of(self.ssa().value(x).ty()).map(|r| r.0);
                    // 之间的 op 读写同一个物理寄存器（别的实参拷贝写别的寄存器，不算）
                    let same = |v: ValueId| self.isa.reg_of(self.ssa().value(v).ty()).is_some_and(|(k, m)| Some(k) == class && m == Some(n));
                    let clash = ops[ki + 1..ci].iter().any(|&o| self.ssa().op(o).operands().iter().chain(self.ssa().op(o).results()).any(|&v| same(v)));
                    if clash {
                        continue;
                    }
                    self.cx.ssa.op_mut(c).move_to(At::Before(call));
                }
                self.order_call_arg_copies(call);
            }
        }
    }

    /// 紧挨调用之前的那串实参拷贝（`x_i ← v_i`）按并行搬运的次序排：`v_j` 是从固定寄存器 `x_i` 拷来的（上一个调用的返回值、
    /// 入口形参）时，写 `x_i` 的拷贝排在读 `v_j` 的拷贝之后，`v_j` 就能留在 `x_i` 里、拷贝两端相同被删。原来按实参次序先写
    /// x0：serde_json parse_unicode_escape 的出错路径（约 10 处）`bl; add x14, x0; add x2, x1; add x0, x10; add x1, x14`，
    /// 返回值先倒去 x14，按次序是 `add x2, x1; add x1, x0; add x0, x10`。有环时剩下的照原次序
    fn order_call_arg_copies(&mut self, call: OpId) {
        let roles = self.isa.roles();
        let args = self.ssa().op(call).operands().to_vec();
        // 从调用往前、连续的实参拷贝：（拷贝，写的寄存器，源从哪个固定寄存器拷来）
        let mut run: Vec<(OpId, (RegClass, u8), Option<(RegClass, u8)>)> = Vec::new();
        let mut at = self.ssa().op(call).prev();
        while let Some(c) = at {
            let Some(src) = roles.copy_src(self.ssa(), c) else { break };
            let [r] = self.ssa().op(c).results() else { break };
            let r = *r;
            // 源须是虚拟寄存器：读物理寄存器的拷贝换次序可能读到别的拷贝刚写的值
            if !args.contains(&r) || !matches!(self.isa.reg_of(self.ssa().value(src).ty()), Some((_, None))) {
                break;
            }
            let Some((k, Some(n))) = self.isa.reg_of(self.ssa().value(r).ty()) else { break };
            let home = self.ssa().value(src).defining_op().and_then(|d| roles.copy_src(self.ssa(), d)).and_then(|h| match self.isa.reg_of(self.ssa().value(h).ty()) {
                Some((hk, Some(hn))) => Some((hk, hn)),
                _ => None,
            });
            run.push((c, (k, n), home));
            at = self.ssa().op(c).prev();
        }
        if run.len() < 2 {
            return;
        }
        run.reverse();
        let mut order = Vec::with_capacity(run.len());
        let mut left = run;
        while !left.is_empty() {
            let pick = (0..left.len()).find(|&i| !left.iter().enumerate().any(|(j, x)| j != i && x.2 == Some(left[i].1))).unwrap_or(0);
            order.push(left.remove(pick).0);
        }
        for c in order {
            self.cx.ssa.op_mut(c).move_to(At::Before(call));
        }
    }

    fn remat_before(&mut self, d: OpId, at: OpId) -> ValueId {
        let mut map = Mapping::new();
        for x in self.ssa().op(d).operands().to_vec() {
            // 入口块参数（零寄存器）原样用，不重装
            let Some(def) = self.ssa().value(x).defining_op() else { continue };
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
    /// 组元组的合并（同 LLVM 合并 REG_SEQUENCE）：组元组前拷进第 `i` 个单元的输入，只给这次拷贝用、在同一块里定义、
    /// 定义到拷贝之间没有调用也没人读写那个单元时，把定义直接改到那个单元上；拷贝成了自拷贝，由 [`Func::drop_self_copies`] 删掉。
    /// 输入是读改写链（`ext` 起头、一串 `ins` 复用它）时整条链一起改：链上每个值都只给下一环用、同一块、原是虚拟寄存器。
    /// 输入本身（链尾）还有别的用处时（同一块里），查冲突的区间延到它最后一次被用，元组与拷贝的结果读这个单元不算冲突
    /// （元组只被读，单元里一直是这个值）
    fn merge_tuple_inputs(&mut self, prog: &Prog, env: &MachineEnv) {
        let roles = self.isa.roles();
        let virt: BTreeSet<ValueId> = prog.virtual_defs().iter().copied().collect();
        for t in self.ops() {
            if self.isa.tuple_op(self.ssa(), t) != Some(TupleOp::Make) {
                continue;
            }
            for i in 0..self.ssa().op(t).operands().len() {
                let m = self.ssa().op(t).operand(i);
                let Some(mv) = self.ssa().value(m).defining_op() else { continue };
                let Some(p) = roles.copy_src(self.ssa(), mv) else { continue };
                let Some((base, Some(u))) = self.isa.reg_of(self.ssa().value(m).ty()) else { continue };
                let Some(b) = self.ssa().op(mv).parent_block() else { continue };
                if self.ssa().value(m).uses().len() != 1 {
                    continue;
                }
                // 从拷贝的源往回沿读改写走到链头：链上的值（与其定义）
                let ssa = self.ssa();
                let mut chain: Vec<ValueId> = Vec::new();
                let mut head = None;
                let mut v = p;
                loop {
                    let ok = (v == p || ssa.value(v).uses().len() == 1) && virt.contains(&v) && matches!(self.isa.reg_of(ssa.value(v).ty()), Some((c, Some(_))) if c == base);
                    let Some(d) = ssa.value(v).defining_op().filter(|&d| ok && ssa.op(d).parent_block() == Some(b)) else { break };
                    if roles.is_call(ssa, d) || self.isa.tuple_op(ssa, d).is_some() || chain.len() > 64 {
                        break;
                    }
                    chain.push(v);
                    let k = ssa.op(d).results().iter().position(|&r| r == v).expect("v 是 d 的结果");
                    match roles.tied_defs(ssa, d).iter().find(|&&(r, _)| r == k) {
                        Some(&(_, q)) => v = ssa.op(d).operand(q),
                        None => {
                            head = Some(d);
                            break;
                        }
                    }
                }
                let Some(d) = head else { continue };
                let unit = Loc::Reg(base.index() as u8, u);
                let touches = |v: ValueId| {
                    !chain.contains(&v)
                        && v != m
                        && v != self.ssa().op(t).result(0)
                        && match self.isa.reg_of(ssa.value(v).ty()) {
                            Some((c, Some(n))) => pieces(env, c, Loc::Reg(c.index() as u8, n)).contains(&unit),
                            _ => false,
                        }
                };
                let ops: Vec<OpId> = ssa.block(b).ops().collect();
                let (Some(from), Some(to)) = (ops.iter().position(|&o| o == d), ops.iter().position(|&o| o == mv)) else { continue };
                if from >= to {
                    continue;
                }
                // 输入的其他用处：都在这一块里，区间延到最后一个
                let Some(last) = ssa.value(p).uses().iter().map(|u| ops.iter().position(|&o| o == u.op)).collect::<Option<Vec<usize>>>().and_then(|v| v.into_iter().max()) else { continue };
                let to = to.max(last);
                let ok = ops[from..to].iter().all(|&o| (o == d || !roles.is_call(ssa, o)) && !ssa.op(o).operands().iter().chain(ssa.op(o).results()).any(|&v| touches(v)));
                if !ok {
                    continue;
                }
                for v in chain {
                    let ty = self.isa.assign(self.ssa().value(v).ty(), u);
                    let h_ty = self.cx.ssa.interners().legacy_ty(&ty);
                    self.cx.ssa.value_mut(v).set_ty(h_ty);
                }
            }
        }
    }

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
        let h_ty = self.cx.ssa.interners().legacy_ty(&ty);
        self.cx.ssa.block_mut(entry).add_arg(h_ty, None)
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

    /// 先删掉入口到不了的块（unoalloc 只从入口块起看块，到不了的块里的值它不认识）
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

    /// 值 `v` 写成（根，常量）：沿"某值 + 立即数"（[`Isa::imm_offset`]）与后变址写回的基址（[`Isa::post_inc`]）往上找，
    /// 至多 4 层
    fn iv_root(&self, mut v: ValueId) -> (ValueId, i64) {
        let roles = self.isa.roles();
        let mut acc = 0i64;
        for _ in 0..4 {
            let Some(d) = self.ssa().value(v).defining_op() else { break };
            if let Some((base, k)) = self.isa.imm_offset(self.ssa(), d) {
                v = base;
                acc += k;
                continue;
            }
            let Some(inc) = self.isa.post_inc(self.ssa(), d) else { break };
            let Some(&(_, k)) = roles.tied_defs(self.ssa(), d).iter().find(|&&(ri, _)| self.ssa().op(d).results().get(ri) == Some(&v)) else { break };
            let Some(&base) = self.ssa().op(d).operands().get(k) else { break };
            v = base;
            acc += inc;
        }
        (v, acc)
    }

    /// 同一归纳变量的两个块参数合成一个（同 LLVM IndVarSimplify / LSR 把同步长的归纳变量收成一个；原试验开关 MLIRUNO_EXP_IVMERGE，
    /// eae401906 因 sort 时间不动删掉，用户批照 LLVM 重做成默认：按搬运口径，kern quicksort 插入排序内环回边上 hole / cur 两个块参数
    /// 每圈 `add x9, x7, #0; add x7, x16, #0`，cg-r19 约 4.7M 条搬运，LLVM 是一个指针 + `stur [x, #8]`）：块参数 `a` 在每条进来的边上
    /// 都等于块参数 `b` 加同一个常量 `d`（两边的实参按 [`Self::iv_root`] 同根），`a` 的用处全能改以 `b` 为基址、偏移加 `d`
    /// （[`Isa::rebase`]）时就改，删掉 `a` 与各边上它的实参；实参没别人用、是"某值 + 立即数"的一并删。
    /// kern quicksort 的分区环：空位指针一直是读指针 - 8（每圈 `add x2, x1, #8`、回边 `mov x5, x2`，回边还因此拆出一个块），
    /// LLVM 是 `stur x16, [x12, #-8]`
    fn iv_merge(&mut self) {
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        let mut edges: BTreeMap<BlockId, Vec<(OpId, usize)>> = BTreeMap::new();
        for &b in &blocks {
            let Some(t) = self.ssa().block(b).ops().last() else { continue };
            for (k, &s) in self.ssa().op(t).successors().iter().enumerate() {
                edges.entry(s).or_default().push((t, k));
            }
        }
        for &h in &blocks[1..] {
            let Some(ins) = edges.get(&h).cloned() else { continue };
            let mut i = self.ssa().block(h).args().len();
            while i > 0 {
                i -= 1;
                let a = self.ssa().block(h).args()[i];
                if !self.isa.reg_of(self.ssa().value(a).ty()).is_some_and(|(_, n)| n.is_none()) {
                    continue;
                }
                let n = self.ssa().block(h).args().len();
                let found = (0..n).filter(|&j| j != i).find_map(|j| {
                    let b = self.ssa().block(h).args()[j];
                    if self.ssa().value(b).ty_id() != self.ssa().value(a).ty_id() {
                        return None;
                    }
                    let mut delta = None;
                    for &(t, k) in &ins {
                        let xs = self.branches.operands(self.ssa(), t, k)?;
                        let (ra, ka) = self.iv_root(*xs.get(i)?);
                        let (rb, kb) = self.iv_root(*xs.get(j)?);
                        if ra != rb || delta.is_some_and(|d| d != ka - kb) {
                            return None;
                        }
                        delta = Some(ka - kb);
                    }
                    let d = delta?;
                    let uses: Vec<OpId> = self.ssa().value(a).uses().iter().map(|u| u.op).collect();
                    uses.iter().all(|&u| self.isa.rebase(&mut self.cx, u, a, b, d, false)).then_some((b, d, uses))
                });
                let Some((b, d, mut uses)) = found else { continue };
                uses.dedup();
                for u in uses {
                    let done = self.isa.rebase(&mut self.cx, u, a, b, d, true);
                    debug_assert!(done, "检查过能改");
                }
                let mut dead = Vec::new();
                for &(t, k) in &ins {
                    let Some(mut xs) = self.branches.operands(self.ssa(), t, k) else { continue };
                    dead.push(xs.remove(i));
                    self.branches.set_operands(self.cx.ssa, t, k, xs);
                }
                self.cx.ssa.block_mut(h).erase_arg(i);
                for v in dead {
                    if let Some(o) = self.ssa().value(v).defining_op()
                        && !self.ssa().value(v).has_uses()
                        && self.ssa().op(o).results().len() == 1
                        && self.isa.imm_offset(self.ssa(), o).is_some()
                    {
                        self.cx.ssa.op_mut(o).erase();
                    }
                }
            }
        }
    }

    /// 每条进来的边都传同一个值（自己传给自己的不算）的块参数换成那个值，各边上的实参删掉（同 LLVM 的平凡 phi 化简）：
    /// 否则每条边上都要一次搬运。只换虚拟寄存器里、类型相同的值（物理寄存器的值不延长它的活跃范围）。SSA 里每条边都传的
    /// 值支配所有前驱，也就支配这个块
    /// 块参数 `p` 沿一条边换成 `v = p + off`（如循环里指针 `p - 4` 传回循环头）时，`p` 在 `v` 定义之后的用处若是（`p` + 立即数），
    /// 改成从 `v` 算（`p - 2` → `v + 2`），`p` 就死在 `v` 的定义处、能和 `v` 分到同一寄存器，回边上不用再拷贝（同 LLVM LSR 把同一归纳变量的
    /// 多个偏移收成一个）。`p` 在 `v` 定义之前的用处不动；之后的（同块里定义之后的，以及 `v` 的定义块严格支配、从环头出发不经定义块
    /// 走不到的块里的——那里 `p` 一定还是本圈的值）都能改才改。原试验开关 MLIRUNO_EXP_REBASE（b7f240293）照 LLVM LSR 改成默认：
    /// cg-r21 kern quicksort 插入排序环出口块 `str x3, [x7]` 用旧指针，回边每圈 `add x7, x9, #0`，2.34M 条搬运
    fn iv_rebase(&mut self) {
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        let mut edges: BTreeMap<BlockId, Vec<(OpId, usize)>> = BTreeMap::new();
        for &b in &blocks {
            let Some(t) = self.ssa().block(b).ops().last() else { continue };
            for (k, &s) in self.ssa().op(t).successors().iter().enumerate() {
                edges.entry(s).or_default().push((t, k));
            }
        }
        // 块下标、后继、支配树（改 v 定义块之外的用处要用）
        let index: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(k, &b)| (b, k)).collect();
        let sv: Vec<Vec<usize>> = blocks
            .iter()
            .map(|&b| self.ssa().block(b).ops().last().map(|t| self.ssa().op(t).successors().iter().filter_map(|s| index.get(s).copied()).collect()).unwrap_or_default())
            .collect();
        let dom = moremath::DomTree::new(&sv[..], 0);
        let sdom = |a: usize, b: usize| dom.strictly_dominates(a, b);
        for &h in &blocks[1..] {
            let Some(ins) = edges.get(&h) else { continue };
            for i in 0..self.ssa().block(h).args().len() {
                let p = self.ssa().block(h).args()[i];
                for &(t, k) in ins {
                    let Some(v) = self.branches.operands(self.ssa(), t, k).and_then(|xs| xs.get(i).copied()) else { continue };
                    let Some(d) = self.ssa().value(v).defining_op() else { continue };
                    let Some((base, off)) = self.isa.imm_offset(self.ssa(), d) else { continue };
                    let Some(b) = self.ssa().op(d).parent_block() else { continue };
                    if base != p || self.ssa().value(v).ty_id() != self.ssa().value(p).ty_id() {
                        continue;
                    }
                    let ops: Vec<OpId> = self.ssa().block(b).ops().collect();
                    let Some(at) = ops.iter().position(|&o| o == d) else { continue };
                    // 从 h 出发、不经 b 能走到的块：这些块里 p 可能已是新一圈的值、v 还是上一圈的
                    let outside = |ub: BlockId| -> bool {
                        let (Some(&bi), Some(&hi), Some(&ui)) = (index.get(&b), index.get(&h), index.get(&ub)) else { return false };
                        if !sdom(bi, ui) {
                            return false;
                        }
                        let mut seen = vec![false; sv.len()];
                        let mut work = vec![hi];
                        while let Some(x) = work.pop() {
                            if x == bi || seen[x] {
                                continue;
                            }
                            seen[x] = true;
                            if x == ui {
                                return false;
                            }
                            work.extend(sv[x].iter().copied());
                        }
                        true
                    };
                    let mut later = Vec::new();
                    let mut ok = true;
                    for u in self.ssa().value(p).uses() {
                        if u.op == d {
                            continue;
                        }
                        let same_ty = self.ssa().op(u.op).results().iter().all(|&r| self.ssa().value(r).ty_id() == self.ssa().value(p).ty_id());
                        match ops.iter().position(|&o| o == u.op) {
                            Some(j) if j < at => {}
                            Some(_) if same_ty => later.push(u.op),
                            None if same_ty && self.ssa().op(u.op).parent_block().is_some_and(outside) =>
                            {
                                later.push(u.op)
                            }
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

    /// 第 2 步：多后继的跳转里，带实参的边与通往多前驱块（入口块算多一个前驱）的边拆出一个块
    fn split_edges(&mut self) -> Result<(), String> {
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        // 当前块在 region 里的位置：原序号加上已插在它前面的新块数（落空边的新块紧插在各自的块之后，别的放在末尾）
        let mut inserted = 0usize;
        let mut preds: BTreeMap<BlockId, usize> = BTreeMap::new();
        preds.insert(blocks[0], 1);
        for &b in &blocks {
            let Some(t) = self.ssa().block(b).ops().last() else { continue };
            for &s in self.ssa().op(t).successors() {
                *preds.entry(s).or_default() += 1;
            }
        }
        for (pos, b) in blocks.into_iter().enumerate() {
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
                    let at = pos + inserted;
                    debug_assert_eq!(self.ssa().region(self.region).blocks().get(at), Some(&b));
                    inserted += 1;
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
    fn spill_regs(&self, prog: &Prog, out: &Output, regs: &RegFile, env: &MachineEnv) -> Result<BTreeMap<usize, u8>, String> {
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
            for item in out.block_insts_and_edits(prog, unoalloc::Block::new(bi)) {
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
                            let l = Loc::of(a)?;
                            match a.as_reg() {
                                // 元组占的各单元都算用到
                                Some(r) => env.units(r).for_each(|u| note(Loc::Reg(u.class().index() as u8, u.hw_enc() as u8), &mut used)),
                                None => note(l, &mut used),
                            }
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

    /// 第 4 步：按 unoalloc 的结果改 IR（`slots`：溢出槽区起点；`in_regs`：改放进寄存器的槽）。返回用到的被调用者保存寄存器
    #[allow(clippy::too_many_arguments)]
    fn rewrite(&mut self, prog: &Prog, out: &Output, regs: &RegFile, slots: i64, in_regs: &BTreeMap<usize, u8>, env: &MachineEnv) -> Result<BTreeSet<(RegClass, u8)>, String> {
        // 有寄存器元组类：元组值按单元记位置（搬运已由分配器拆成逐个单元的）
        let tupled = !self.isa.tuples().is_empty();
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
            for item in out.block_insts_and_edits(prog, unoalloc::Block::new(bi)) {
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
                                    st.at.insert(l, Held { vregs: vec![vr], value: Some(v), part: None });
                                }
                                Slot::Param(vr) => match st.at.get_mut(&l) {
                                    Some(h) => h.vregs.push(vr),
                                    None => return Err(format!("块参数 {vr:?} 所在的 {l:?} 里什么都没有")),
                                },
                                Slot::Use(i, vr) => {
                                    let ps = if tupled { pieces(env, vr.class(), l) } else { Vec::new() };
                                    let v = if ps.len() > 1 { self.tuple_value(prog, &mut st, &mut c, vr, l, &ps)? } else { st.value(l, vr)? };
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
                        // 组元组：结果早定义、不与输入共用寄存器，不在对应单元上的输入先拷过去
                        if tupled
                            && let Some(o) = op
                            && self.isa.tuple_op(self.ssa(), o) == Some(TupleOp::Make)
                        {
                            let k = prog.slots(inst).iter().position(|s| matches!(s, Slot::Def(..))).ok_or_else(|| String::from("组元组没有结果"))?;
                            let Slot::Def(_, vr) = prog.slots(inst)[k] else { unreachable!() };
                            for (i, u) in pieces(env, vr.class(), Loc::of(allocs[k])?).into_iter().enumerate() {
                                let Loc::Reg(_, want) = u else { return Err(String::from("元组被分到了栈槽")) };
                                let v = self.ssa().op(o).operand(i);
                                if self.isa.reg_of(self.ssa().value(v).ty()).and_then(|r| r.1) != Some(want) {
                                    let m = self.isa.mv(&mut self.cx, &mut c, v, want);
                                    self.cx.ssa.op_mut(o).set_operand(i, m);
                                }
                            }
                        }
                        // 调用破坏的寄存器里不再有东西
                        for r in prog.clobbers(inst) {
                            st.at.remove(&Loc::Reg(r.class().index() as u8, r.hw_enc() as u8));
                        }
                        // 再写：结果的类型换成分到的寄存器
                        let mut after: Vec<(ValueId, Loc, VReg)> = Vec::new();
                        for (k, slot) in prog.slots(inst).iter().enumerate() {
                            let Slot::Def(i, vr) = *slot else { continue };
                            let l = Loc::of(allocs[k])?;
                            let Loc::Reg(_, n) = l else { return Err(String::from("结果被分到了栈槽")) };
                            let o = op.expect("真指令");
                            let r = self.ssa().op(o).result(i);
                            let ps = if tupled { pieces(env, vr.class(), l) } else { Vec::new() };
                            if ps.len() > 1 {
                                // 元组：各单元都记上
                                let t = self.isa.assign(self.ssa().value(r).ty(), n);
                                let h_ty = self.cx.ssa.interners().legacy_ty(&t);
                                self.cx.ssa.value_mut(r).set_ty(h_ty);
                                for (j, &u) in ps.iter().enumerate() {
                                    note(u, &mut saved);
                                    st.at.insert(u, Held { vregs: vec![vr], value: Some(r), part: Some(Part { index: j as u8, whole: true }) });
                                }
                                continue;
                            }
                            note(l, &mut saved);
                            // 取元组单元：结果就位在那个单元上；分到别的寄存器时在 op 之后拷过去
                            let unit = match (tupled, self.isa.tuple_op(self.ssa(), o)) {
                                (true, Some(TupleOp::Get(idx))) => {
                                    let tuple = self.ssa().op(o).operand(0);
                                    let Some((tc, Some(first))) = self.isa.reg_of(self.ssa().value(tuple).ty()) else {
                                        return Err(String::from("取元组单元的元组不在寄存器里"));
                                    };
                                    match pieces(env, tc, Loc::Reg(tc.index() as u8, first)).get(usize::from(idx)) {
                                        Some(&Loc::Reg(_, u)) => Some(u),
                                        _ => return Err(format!("元组没有第 {idx} 个单元")),
                                    }
                                }
                                _ => None,
                            };
                            match unit {
                                Some(u) if u != n => {
                                    let t = self.isa.assign(self.ssa().value(r).ty(), u);
                                    let h_ty = self.cx.ssa.interners().legacy_ty(&t);
                                    self.cx.ssa.value_mut(r).set_ty(h_ty);
                                    after.push((r, l, vr));
                                }
                                _ => {
                                    let t = self.isa.assign(self.ssa().value(r).ty(), n);
                                    let h_ty = self.cx.ssa.interners().legacy_ty(&t);
                                    self.cx.ssa.value_mut(r).set_ty(h_ty);
                                    st.at.insert(l, Held { vregs: vec![vr], value: Some(r), part: None });
                                }
                            }
                        }
                        if let Some(o) = op {
                            c.at = At::After(o);
                        }
                        for (r, l, vr) in after {
                            let Loc::Reg(_, n) = l else { unreachable!() };
                            let m = self.isa.mv(&mut self.cx, &mut c, r, n);
                            st.at.insert(l, Held { vregs: vec![vr], value: Some(m), part: None });
                        }
                    }
                }
            }
            ends[bi] = Some(st);
        }
        Ok(saved)
    }

    /// unoalloc 的一次搬运：寄存器间拷贝、读栈槽、写栈槽（`in_regs` 里的槽是另一类的寄存器，跨类拷贝）
    #[allow(clippy::too_many_arguments)]
    fn edit(&mut self, prog: &Prog, st: &mut State, c: &mut Cursor, from: Loc, to: Loc, slots: i64, in_regs: &BTreeMap<usize, u8>, regs: &RegFile) -> Result<(), String> {
        let mut held = st.at.get(&from).cloned().ok_or_else(|| format!("搬运的源 {from:?} 里什么都没有"))?;
        // 元组就位在这里的一个单元单独搬：先就位地取出这个单元
        if let Some(p) = held.part
            && p.whole
        {
            let piece = self.isa.tuple_get(&mut self.cx, c, held.value.expect("寄存器里有值"), p.index);
            held.value = Some(piece);
            held.part = Some(Part { whole: false, ..p });
            st.at.insert(from, held.clone());
        }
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
            (Loc::Slot(s), Loc::Reg(_, n)) if held.part.is_some() => {
                let ty = self.isa.tuple_part_ty(self.ssa().value(prog.value(held.vregs[0])).ty(), n);
                Some(self.isa.load(&mut self.cx, c, &ty, sp1, slots + 8 * s as i64, n))
            }
            (Loc::Slot(s), Loc::Reg(_, n)) => {
                // 共用这个位置的值里最宽的（同宽取头一个）：块参数比跳转实参宽时按块参数读满
                let widest = held.vregs.iter().map(|&vr| prog.value(vr)).fold(None, |best: Option<ValueId>, v| match best {
                    Some(b) if self.isa.reg_bytes(self.ssa().value(v).ty()) <= self.isa.reg_bytes(self.ssa().value(b).ty()) => Some(b),
                    _ => Some(v),
                });
                let v = widest.ok_or_else(|| format!("栈槽 {s} 里没有值"))?;
                // 读回可重算的值（常量、表地址：几条不访存的指令，[`Func::remat_chain`]）时在用处重算、不读栈槽（同 LLVM
                // InlineSpiller::reMaterializeFor；x86 div32_const 的魔数 movabs、deflate decompress_fast 的 adrp 表地址溢出进栈、
                // 环里每圈读回）
                let remat = if held.vregs.len() == 1
                    && let Some(d) = self.ssa().value(v).defining_op()
                {
                    self.remat_into(c, d, n)
                } else {
                    None
                };
                match remat {
                    Some(r) => Some(r),
                    None => {
                        let ty = self.isa.assign(self.ssa().value(v).ty(), n);
                        Some(self.isa.load(&mut self.cx, c, &ty, sp1, slots + 8 * s as i64, n))
                    }
                }
            }
            (Loc::Reg(..), Loc::Slot(s)) => {
                self.isa.spill(&mut self.cx, c, held.value.expect("寄存器里有值"), sp1, slots + 8 * s as i64);
                None
            }
            (Loc::Slot(_), Loc::Slot(_)) => return Err(String::from("unoalloc 给了栈槽到栈槽的搬运")),
        };
        st.at.insert(to, Held { vregs: held.vregs, value, part: held.part });
        Ok(())
    }

    /// 元组 vreg `vr` 在寄存器 `l`（各单元 `ps`）里的值：各单元还是原来那个就位的元组时直接用它，否则就位地重组一个
    fn tuple_value(&mut self, prog: &Prog, st: &mut State, c: &mut Cursor, vr: VReg, l: Loc, ps: &[Loc]) -> Result<ValueId, String> {
        let mut held: Vec<Held> = Vec::new();
        let mut same = true;
        for (j, u) in ps.iter().enumerate() {
            let h = st.at.get(u).filter(|h| h.vregs.contains(&vr) && h.part.is_some_and(|p| usize::from(p.index) == j)).cloned();
            let h = h.ok_or_else(|| format!("unoalloc 说 {vr:?} 的第 {j} 个单元在 {u:?}，这里记的不是它"))?;
            if h.value.is_none() {
                return Err(format!("{u:?} 是栈槽，不能直接当 operand"));
            }
            same &= h.part.is_some_and(|p| p.whole) && h.value == held.first().map_or(h.value, |f| f.value);
            held.push(h);
        }
        if same {
            return held.first().and_then(|h| h.value).ok_or_else(|| String::from("空元组"));
        }
        let mut parts: Vec<ValueId> = Vec::new();
        for (j, h) in held.iter().enumerate() {
            let v = h.value.expect("寄存器里有值");
            parts.push(if h.part.is_some_and(|p| p.whole) { self.isa.tuple_get(&mut self.cx, c, v, j as u8) } else { v });
        }
        let Loc::Reg(_, n) = l else { return Err(String::from("元组不在寄存器里")) };
        let ty = self.isa.assign(self.ssa().value(prog.value(vr)).ty(), n);
        let t = self.isa.tuple_make(&mut self.cx, c, &parts, &ty);
        for (j, (&u, h)) in ps.iter().zip(held).enumerate() {
            st.at.insert(u, Held { vregs: h.vregs, value: Some(t), part: Some(Part { index: j as u8, whole: true }) });
        }
        Ok(t)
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
                let h_ty = self.cx.ssa.interners().legacy_ty(&t);
                self.cx.ssa.value_mut(r).set_ty(h_ty);
            }
        }
    }
}

/// 类 `class` 的物理寄存器 `n` 的类型（取该类的缺省类型）
fn phys(isa: &impl Isa, regs: &RegFile, class: RegClass, n: u8) -> Type<'static> {
    let k = regs.class(class).expect("寄存器表里有这一类");
    isa.assign(&k.ty, n)
}

/// `RegClass::index` 的反过来
fn class_of(c: u8) -> RegClass {
    RegClass::new(c)
}
