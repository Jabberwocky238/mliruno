//! 寄存器分配与栈帧的通用部分，不是 pass。分配交给 unoalloc（Ion）；各目标（`riscv_regalloc.rs`、`aarch64_regalloc.rs`）
//! 只给三样：
//!
//! - 寄存器表 [`RegFile`]（数据）：每类寄存器里调用者保存的（先用）与被调用者保存的，sp / 帧指针 / 返回地址的编号；
//! - op 角色表 [`Roles`]（op 结构体实现 [`MachineOp`]，登记在 `behaviors/machine/`）：拷贝、读改写绑定的 operand、调用、返回、
//!   落空的后继、相对 sp 的偏移；跳转传给各后继的实参用行为"分支"（[`Behaviors::branch`]）；
//! - 发射 [`Isa`]：寄存器类型的读写，拷贝、读写栈槽、调 sp、无条件跳转 / 落空怎么出指令。
//!
//! 对每个有函数体的 `func.func`（跑在选指令之后）：
//! 可省的分配前优化是单独的 pass（[`super::PreRegAlloc`]），不跑它分配结果也正确。
//!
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

use crate::consts::CtxBuild;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{BlockId, TypeData, IdMap, IdSet, Op, OpId, RegionId, Ty, ValueId, Context};
use mlirformat::dialects::func;
use mlircontext::{At, Mapping, StaticSingleAssignment};
use mlirformat::Const;
use unoalloc::{Algorithm, Allocation, Edit, InstOrEdit, Machine, MachineEnv, Output, PReg, PRegSet, RegClass, RegWidth, RegallocOptions, VReg};

use crate::analysis::natural_loops;
use crate::behaviors::Roles;
use super::regalloc_prog::{Prog, Slot};
use super::simplify_regions::erase_unreachable_blocks;
use crate::PassRewriter;

/// 往 `at` 处依次插 op：`Before` 一直插在那个 op 前，其余插在上一个插入的 op 后
pub(super) struct Cursor {
    pub(super) at: At,
}

impl Cursor {
    /// 在这里插 op `t`
    pub(super) fn put<T: Op>(&mut self, rw: &mut PassRewriter<'_, '_>, t: &T) -> OpId {
        let op = rw.create_at(t, self.at);
        match self.at {
            At::Before(_) | At::End(_) => {}
            At::Start(_) | At::After(_) => self.at = At::After(op),
        }
        op
    }

    /// 在这里插单结果的 op `t`，返回结果
    pub(super) fn val<T: Op>(&mut self, rw: &mut PassRewriter<'_, '_>, t: &T) -> ValueId {
        let o = self.put(rw, t);
        rw.ssa().op(o).results()[0]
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
    pub(super) ty: Ty,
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

    pub(super) fn is_callee(&self, c: RegClass, n: u8) -> bool {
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
    fn regs(&self, ctx: &Context, with_fp: bool) -> RegFile;
    /// 函数 `region` 用的寄存器表（缺省同 [`Isa::regs`]；aarch64 在有向量值时不用只保存低半的 v8–v15）
    fn regs_in(&self, _ssa: &StaticSingleAssignment<'_>, _roles: Roles<'_>, _region: RegionId, with_fp: bool) -> RegFile {
        let ctx = _ssa.ctx();
        self.regs(ctx, with_fp)
    }
    /// 大偏移现算地址用的临时寄存器（类、编号）与栈上偏移的上限（字节）：分配器先把它当普通寄存器用，分配后栈帧可能超过
    /// 上限时不用它重分一次（同 LLVM 不固定预留，只在大栈帧里借；[`Job::allocate`]）。缺省没有
    fn addr_scratch(&self) -> Option<(RegClass, u8, i64)> {
        None
    }
    /// 值的寄存器：类与物理编号（`None` 为虚拟）；不是寄存器为 `None`
    fn reg_of(&self, ctx: &Context, t: Ty) -> Option<(RegClass, Option<u8>)>;
    /// 把寄存器类型 `t` 换成物理寄存器 `n`（保留位宽等其余信息）
    fn assign(&self, ctx: &Context, t: Ty, n: u8) -> Ty;
    /// 分配前非做不可的目标处理
    fn prepare(&self, _rw: &mut PassRewriter<'_, '_>, _region: RegionId) {}
    /// 分配前可省的目标优化（[`super::PreRegAlloc`]）：如交换两地址指令的操作数
    fn commute(&self, _rw: &mut PassRewriter<'_, '_>, _region: RegionId) {}
    /// 终结符展开时可能暗改、又不在结果里的寄存器（aarch64 的跳转表用 x16 / x17）
    fn branch_scratch(&self) -> &[(RegClass, u8)] {
        &[]
    }
    /// 只写低几个字节、其余位清零的寄存器类型：（写的字节数，寄存器全宽字节数），见 [`redundant_slot_stores`](super::machine::redundant_slot_stores)
    fn narrow(&self, _ctx: &Context, _t: Ty) -> Option<(u64, u64)> {
        None
    }
    /// 物理寄存器间的拷贝：寄存器 `dst` = `src`，按类型 `ty` 的宽度（`src` 可能是一条边传来的较窄的值，拷的却是较宽的块参数）
    fn mv(&self, rw: &mut PassRewriter<'_, '_>, c: &mut Cursor, src: ValueId, ty: Ty, dst: u8) -> ValueId;
    /// 从 `base + off` 读出类型为 `ty` 的值到寄存器 `rd`
    fn load(&self, rw: &mut PassRewriter<'_, '_>, c: &mut Cursor, ty: Ty, base: ValueId, off: i64, rd: u8) -> ValueId;
    /// 把 `v` 存到 `base + off`（槽的大小由 [`Isa::IntWidth`] / [`Isa::FloatWidth`] 推出）
    fn store(&self, rw: &mut PassRewriter<'_, '_>, c: &mut Cursor, v: ValueId, base: ValueId, off: i64);
    /// 溢出：把 `v` 写进它的溢出槽（缺省同 [`Isa::store`]）。同一个槽先后放共用一个位置的几个值（跳转实参与块参数，
    /// 如向量累加器的初值是 64 位的 `d`、块参数是 128 位的 `q`），写入要写满之后按最宽的值读回的宽度
    fn spill(&self, rw: &mut PassRewriter<'_, '_>, c: &mut Cursor, v: ValueId, base: ValueId, off: i64) {
        self.store(rw, c, v, base, off);
    }
    /// 寄存器类型 `t` 的字节数：搬运时取共用这个位置的各值里最宽的类型
    fn reg_bytes(&self, _ctx: &Context, _t: Ty) -> u32 {
        8
    }
    /// 把 `a`、`b` 存到相邻的两个 8 字节槽 `base + off`、`base + off + 8`（序言保存被调用者保存寄存器用；aarch64 用 `stp`）
    fn store_pair(&self, rw: &mut PassRewriter<'_, '_>, c: &mut Cursor, a: ValueId, b: ValueId, base: ValueId, off: i64) {
        self.store(rw, c, a, base, off);
        self.store(rw, c, b, base, off + 8);
    }
    /// 从相邻的两个 8 字节槽读回通用寄存器 `ra`、`rb`（类型 `ty`；尾声恢复用；aarch64 用 `ldp`）
    fn load_pair(&self, rw: &mut PassRewriter<'_, '_>, c: &mut Cursor, ty: Ty, base: ValueId, off: i64, ra: u8, rb: u8) {
        self.load(rw, c, ty, base, off, ra);
        self.load(rw, c, ty, base, off + 8, rb);
    }
    /// 通用寄存器 `rd = base + v`（`base` 是 sp 或帧指针等；`v` 可为负，可放不进立即数）
    fn add_const(&self, rw: &mut PassRewriter<'_, '_>, c: &mut Cursor, base: ValueId, v: i64, rd: u8) -> ValueId;

    /// `op` 除了常量（[`MachineOp::remat`]）之外也能在别处原样重算：不读寄存器，或只读同一条重算链上的值、永不改变的
    /// 寄存器（零寄存器）。aarch64：`adrp`、`add :lo12:sym`（读 `adrp`）、`orr` 立即数读零寄存器（读回溢出值时重算，见
    /// [`Func::remat_chain`]）
    fn remat_op(&self, _ssa: &StaticSingleAssignment<'_>, _op: OpId) -> bool {
        false
    }

    /// 后变址（读写后基址加常量，如 aarch64 的 `str x, [x1], #16`）的增量；不是后变址给 `None`
    fn post_inc(&self, _ssa: &StaticSingleAssignment<'_>, _op: OpId) -> Option<i64> {
        None
    }

    /// "基址 + 常量" `op`（`add` / `sub` 立即数）改以 `to` 为基址、常量加 `delta`，在 `c` 处新建一条，给出结果（原来的不动）；
    /// 放不下给 `None`
    fn readd(&self, _rw: &mut PassRewriter<'_, '_>, _c: &mut Cursor, _op: OpId, _to: ValueId, _delta: i64) -> Option<ValueId> {
        None
    }
    /// 不带实参地跳到 `dest`（`fall`：落空，`dest` 紧跟在后）
    fn jump(&self, rw: &mut PassRewriter<'_, '_>, c: &mut Cursor, dest: BlockId, fall: bool);
    /// 整数的溢出槽改放进函数没用到的这一类寄存器（不读写内存）；`None` 不做
    fn spill_class(&self) -> Option<RegClass> {
        None
    }
    /// 跨类拷贝（[`Isa::spill_class`] 用）：把 `src` 放进寄存器 `dst`，`ty` 为结果的类型（另一类）
    fn cross_mv(&self, _rw: &mut PassRewriter<'_, '_>, _c: &mut Cursor, _src: ValueId, _ty: Ty, _dst: u8) -> ValueId {
        unreachable!("spill_class 为 None 时不跨类拷贝")
    }
    /// 进入函数时已经压在 `sp_in` 处的字节数（x86 `call` 压的返回地址为 8）：帧大小按 `sp_in - 帧大小` 16 字节对齐取
    /// 在 `c` 处把调用 `call` 改成尾调用（跳转，隐式读参数寄存器与读回的返回地址 `ra`）；不支持时返回 `false`
    fn tail_call(&self, _rw: &mut PassRewriter<'_, '_>, _c: &mut Cursor, _call: OpId, _ra: Option<ValueId>) -> bool {
        false
    }
    /// 调用 `call` 能被 [`Isa::tail_call`] 改成尾调用
    fn can_tail_call(&self, _ssa: &StaticSingleAssignment<'_>, _call: OpId) -> bool {
        false
    }

    fn entry_pushed(&self) -> i64 {
        0
    }

    /// 在 `c` 处（序言之后）放上调用帧信息：CFA = sp + `cfa`，`saves` 为（类，寄存器，相对 CFA 的存放偏移）。
    /// 不出展开信息的目标 / 设置不出
    fn frame_info(&self, _rw: &mut PassRewriter<'_, '_>, _c: &mut Cursor, _cfa: i64, _saves: &[(RegClass, u8, i64)]) {}

    /// 出调用帧信息（[`Isa::frame_info`] 会放上东西）：不返回的函数也要存返回地址
    fn unwind_info(&self) -> bool {
        false
    }
    /// 以 `base` 为基址、带立即数偏移的 op `op` 能改成以 `to` 为基址、偏移加 `delta`；`apply` 时就地改写
    fn rebase(&self, _rw: &mut PassRewriter<'_, '_>, _op: OpId, _base: ValueId, _to: ValueId, _delta: i64, _apply: bool) -> bool {
        false
    }
    /// `op` 的第 `i` 个 operand（不固定寄存器的）只能分到编号小于返回值的寄存器（2 的幂）
    fn use_limit(&self, _ssa: &StaticSingleAssignment<'_>, _op: OpId, _i: usize) -> Option<usize> {
        None
    }
    /// `op` 在调用之外额外破坏的通用寄存器
    fn clobbers(&self, _ssa: &StaticSingleAssignment<'_>, _op: OpId) -> Vec<u8> {
        Vec::new()
    }
    /// 寄存器元组类（缺省没有）：分配器按单元查冲突、把元组的搬运拆成逐个单元的；只有给了元组类的目标才会调下面几个元组方法
    fn tuples(&self) -> Vec<Tuple> {
        Vec::new()
    }
    /// `op` 是组元组 / 取元组单元的伪 op
    fn tuple_op(&self, _ssa: &StaticSingleAssignment<'_>, _op: OpId) -> Option<TupleOp> {
        None
    }
    /// 就位地取元组 `tuple`（已分到寄存器）的第 `i` 个单元：结果就是那个单元本身，不出指令
    fn tuple_get(&self, _rw: &mut PassRewriter<'_, '_>, _c: &mut Cursor, _tuple: ValueId, _i: u8) -> ValueId {
        unreachable!("目标没有寄存器元组")
    }
    /// 就位地组元组：`parts` 依次就是类型 `ty`（带首单元编号）的各单元，不出指令
    fn tuple_make(&self, _rw: &mut PassRewriter<'_, '_>, _c: &mut Cursor, _parts: &[ValueId], _ty: Ty) -> ValueId {
        unreachable!("目标没有寄存器元组")
    }
    /// 元组类型 `t` 的一个单元单独放在寄存器 `n` 时的类型（单元单独读回栈槽用）
    fn tuple_part_ty(&self, _ctx: &Context, _t: Ty, _n: u8) -> Ty {
        unreachable!("目标没有寄存器元组")
    }
    /// 比较的操作数是符号扩展、标志的使用者都只看扩展前后一致的条件时，改成直接比较扩展前的窄值，
    /// 扩展没人用了就删；改了为真
    fn narrow_ext_cmp(&self, _rw: &mut PassRewriter<'_, '_>, _op: OpId) -> bool {
        false
    }
    /// `op` 算的是（某值 + 立即数）时给出（那个值，立即数）（[`Func::iv_rebase`]）
    fn imm_offset(&self, _ssa: &StaticSingleAssignment<'_>, _op: OpId) -> Option<(ValueId, i64)> {
        None
    }
}

/// 分配器的配置（`Aarch64RegAlloc` 等）：分配前后的通用 pass 由它得到目标的 [`Isa`]，与分配器用同一套选项
pub(super) trait Config: Send + Sync {
    type Isa: Isa;
    /// 按这份配置的选项给出目标
    fn isa(&self) -> Self::Isa;
    /// 用 Fastalloc（见 [`run`]）
    fn is_fast(&self) -> bool;
    /// 只分配、建栈帧
    fn allocate(&self, exec: &(impl Executor + Sync), rw: &mut PassRewriter<'_, '_>, op: OpId) -> Result<(), String> {
        run(exec, rw, op, &self.isa(), self.is_fast())
    }
}

/// 栈指针（[`Isa::reg_of`] 的写法）
pub(super) fn sp_class(ctx: &Context, isa: &impl Isa) -> Option<(RegClass, Option<u8>)> {
    Some((RegClass::Int, Some(isa.regs(ctx, false).sp)))
}

/// `op` 里有函数体的 `func.func`
pub(super) fn funcs(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Vec<OpId> {
    ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<func::FuncOp>() && !ssa.region(ssa.op(o).regions()[0]).blocks().is_empty()).collect()
}

/// [`funcs`] 的函数体
pub(super) fn bodies(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Vec<RegionId> {
    funcs(ssa, op).into_iter().map(|f| ssa.op(f).regions()[0]).collect()
}

/// 跑在 `op` 里每个有函数体的 `func.func` 上；入口块添了 live-in 参数时签名跟着改。
/// `fast`：用 unoalloc 的 Fastalloc（O0：分配快、产物差些，同 LLVM `-O0` 的 fast 分配器），否则用 Ion
/// 各函数分三相：准备（改 SSA，到 [`Prog`] 建好为止）→ 分配（只读 [`Prog`]，纯计算）→ 收尾（按分配结果改写、建帧）。
/// 先依次准备全部函数，分配交给 `exec` 并行，再按原顺序依次收尾。函数之间没有共享状态（各函数只改自己的区域、
/// 编号只增不复用），产物与逐个函数串行做逐字节相同（统筹核过：开 / 关、线程数 1 / 4，release、dev 全 bench）
pub(super) fn run<I: Isa>(exec: &(impl Executor + Sync), rw: &mut PassRewriter<'_, '_>, op: OpId, isa: &I, fast: bool) -> Result<(), String> {
    let ctx = rw.ctx();
    let algorithm = if fast { Algorithm::Fastalloc } else { Algorithm::Ion };
    let funcs = funcs(rw.ssa(), op);
    // 诊断（MLIRUNO_COALESCE_STATS，不改产物）：每个函数分配前块参数与实参合并的计数 [合上, 重叠, 约束, 复杂度]（unoalloc
    // `Output::coalesce`），往 stderr 打一行
    let stats = std::env::var_os("MLIRUNO_COALESCE_STATS").is_some();
    let mut pending = Vec::with_capacity(funcs.len());
    for &f in &funcs {
        let r = rw.ssa().op(f).regions()[0];
        pending.push(Func::new(rw, r, isa).prepare(ctx, RegallocOptions { validate_ssa: cfg!(debug_assertions), algorithm, coalesce_stats: stats })?);
    }
    let mut outs: Vec<_> = pending.iter().map(|_| None).collect();
    exec.scope(|s| {
        for ((_, job), out) in pending.iter().zip(&mut outs) {
            s.execute(move || *out = Some(job.allocate()), None);
        }
    });
    for ((f, (parked, job)), out) in funcs.into_iter().zip(pending).zip(outs.into_iter().flatten()) {
        if stats && let Ok(o) = &out {
            let name = rw.ssa().op(f).get::<func::FuncOp>().map(|x| x.sym_name).unwrap_or_default();
            let [m, ov, c, cx, ov_from, ov_to, group, sibling] = o.coalesce;
            if std::env::var_os("MLIRUNO_COALESCE_FAILS").is_some() {
                for r in &o.coalesce_fails {
                    std::eprintln!("coalesce-fail\t{name}\tfrom_block={}\tto_block={}\tfrom_v={}\tto_v={}\twhy={}\tclash_from_v={}\tclash_to_v={}", r[0], r[1], r[2], r[3], r[4], r[5] as i64, r[6] as i64);
                }
            }
            std::eprintln!("coalesce\t{name}\tmerged={m}\toverlap={ov}\tconstraint={c}\tcomplexity={cx}\told_live_at_new_def={ov_from}\tnew_live_at_old_def={ov_to}\tgroup_conflict={group}\tsibling_param={sibling}");
        }
        Func::resume(rw, isa, parked).finish(ctx, job, out?)?;
        retype(rw, f)?;
    }
    Ok(())
}

/// 分配之后函数 `f` 的类型：参数取入口块参数（已是物理寄存器类型），没有结果
fn retype(rw: &mut PassRewriter<'_, '_>, f: OpId) -> Result<(), String> {
    let ctx = rw.ctx();
    let entry = rw.ssa().region(rw.ssa().op(f).regions()[0]).blocks()[0];
    let inputs: Vec<Ty> = rw.ssa().block(entry).args().iter().map(|&a| rw.ssa().value(a).ty()).collect();
    if let Some(mut func) = rw.ssa().op(f).get::<func::FuncOp>() {
        func.function_type = ctx.ty(TypeData::Function { inputs: inputs.into(), results: Vec::new().into() });
        if !rw.update(f, &func) {
            return Err(String::from("改不了函数的类型"));
        }
    }
    Ok(())
}

/// 一个函数准备好之后交给分配器的输入，以及收尾还要用的局部量（不借 IR，可以跨线程）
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

/// [`Func`] 去掉对 IR 的借用后的状态：准备和收尾之间放着
struct Parked {
    region: RegionId,
    sp1: ValueId,
    used: i64,
    ra_loads: Vec<OpId>,
    ra_slot: Option<i64>,
    tail_ok: bool,
    ra_store: Option<OpId>,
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

struct Func<'r, 's, 'a, 'i, I: Isa> {
    rw: &'r mut PassRewriter<'s, 'a>,
    isa: &'i I,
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
}

impl<'r, 's, 'a, 'i, I: Isa> Func<'r, 's, 'a, 'i, I> {
    fn new(rw: &'r mut PassRewriter<'s, 'a>, region: RegionId, isa: &'i I) -> Self {
        let ctx = rw.ctx();
        let regs = isa.regs(ctx, false);
        let h_ty = phys(ctx, isa, &regs, RegClass::Int, regs.sp);
        let sp1 = rw.forward(h_ty);
        Self { rw, isa, region, sp1, used: 0, ra_loads: Vec::new(), ra_slot: None, tail_ok: false, ra_store: None }
    }

    /// 收尾时接回准备时的状态
    fn resume(rw: &'r mut PassRewriter<'s, 'a>, isa: &'i I, p: Parked) -> Self {
        let Parked { region, sp1, used, ra_loads, ra_slot, tail_ok, ra_store } = p;
        Self { rw, isa, region, sp1, used, ra_loads, ra_slot, tail_ok, ra_store }
    }

    fn ssa(&self) -> &StaticSingleAssignment<'_> {
        self.rw.ssa()
    }

    /// 准备：建帧要的几步与拆边，到 [`Prog`] 建好为止（改本函数的 SSA；可省的优化在 `pre_regalloc.rs`）；交出不借 IR 的状态和分配的输入
    fn prepare(mut self, ctx: &Context, opts: RegallocOptions) -> Result<(Parked, Job), String> {
        // unoalloc 只从入口块起看块，到不了的块里的值它不认识
        erase_unreachable_blocks(self.rw, &[self.region], &IdSet::default());
        let regs = self.isa.regs(ctx, false);
        let entry = self.ssa().region(self.region).blocks()[0];
        let sp_in = self.live_in(ctx, &regs, entry, RegClass::Int, regs.sp);
        self.outgoing_args(ctx, sp_in)?;
        self.isa.prepare(self.rw, self.region);
        let no_stack_args = self.used == 0;
        let frame = self.frame_extent(sp_in)?;
        self.tail_ok = no_stack_args && frame == 0;
        // 帧对象、栈上传进来的实参经帧指针访问（先用占位值，序言里定义）
        let fp = self.ssa().value(sp_in).has_uses().then(|| {
            let fp = self.rw.forward(phys(ctx, self.isa, &regs, RegClass::Int, regs.fp));
            self.rw.replace_all_uses(sp_in, fp);
            fp
        });
        self.save_return_address(ctx, &regs, entry);
        split_edges(self.rw, self.isa, self.region)?;
        let regs = self.isa.regs_in(self.ssa(), self.rw.behaviors().roles(), self.region, fp.is_none());
        let behaviors = self.rw.behaviors();
        let prog = Prog::new(&self.rw.dominators(self.region), self.isa, &regs, behaviors)?;
        let env = regs.env::<I>(&self.isa.tuples());
        let retry = self.isa.addr_scratch().map(|(c, n, limit)| (regs.without(c, n).env::<I>(&self.isa.tuples()), limit, self.used));
        let Self { region, sp1, used, ra_loads, ra_slot, tail_ok, ra_store, .. } = self;
        Ok((Parked { region, sp1, used, ra_loads, ra_slot, tail_ok, ra_store }, Job { regs, entry, sp_in, frame, fp, prog, env, opts, retry }))
    }

    /// 收尾：按分配结果 `out` 改写、建帧
    fn finish(mut self, ctx: &Context, job: Job, out: Output) -> Result<(), String> {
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
        let mut saved = self.rewrite(ctx, &prog, &out, &regs, slots, &in_regs, &env)?;
        self.merge_tuple_inputs(ctx, &prog, &env);
        if let Some(class) = self.isa.spill_class() {
            saved.extend(in_regs.values().filter(|&&n| regs.is_callee(class, n)).map(|&n| (class, n)));
        }
        // 先挑"丢弃"：跳转实参也算使用，删实参之后就看不出来了
        self.sink(ctx, &prog, &regs);
        self.drop_args(&prog)?;
        self.drop_self_copies(ctx);
        self.drop_ra_save(ctx, &regs, entry);

        // 帧：溢出槽 + 被调用者保存寄存器 + 调用方的帧指针 + 帧对象
        // 出参区 [0, slots) 与保存区（被调用者保存寄存器、帧指针：从这里往上）记在函数 op 上给分配后删死写用：调用 / 陷入只读
        // 这两段（展开器经调用帧信息读保存区；同 LLVM 被调用者保存寄存器的保存槽是固定帧对象、从不删），溢出槽照常判
        if let Some(f) = self.ssa().region(self.region).parent() {
            let a = (ctx.sym(super::machine::OUTGOING_ARGS), ctx.dense_array(64, &[slots, self.used]));
            self.rw.edit_op(f, |o, _| o.set_attr(a.0, a.1));
        }
        let mut saves: Vec<(RegClass, u8, i64)> = Vec::new();
        for (class, n) in saved {
            saves.push((class, n, self.new_slot()));
        }
        // 调用时 sp 须 16 字节对齐；进入时已压了 `pushed` 字节（不调用、也没有帧内容时不动 sp）
        let pushed = self.isa.entry_pushed();
        let calls = ops(self.ssa(), self.region).any(|o| self.rw.behaviors().roles().is_call(self.ssa(), o));
        let frame_size = |used| if pushed != 0 && used + frame == 0 && !calls { 0 } else { (used + frame + pushed + 15) / 16 * 16 - pushed };
        // 叶函数（不调用）不建帧指针（同 LLVM）：经帧指针的访存与地址（`[x29, #-k]`）改成相对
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
                fp_uses.iter().all(|&u| self.isa.rebase(self.rw, u, fp, sp1_at, n0, false))
            }
            _ => false,
        };
        let fp_slot = if drop_fp { None } else { fp.map(|_| self.new_slot()) };
        let n = frame_size(self.used);
        let mut c = Cursor { at: At::Start(entry) };
        if n == 0 {
            self.rw.define(self.sp1, sp_in);
            self.sp1 = sp_in;
        } else {
            let sp1 = self.isa.add_const(self.rw, &mut c, sp_in, -n, regs.sp);
            self.rw.define(self.sp1, sp1);
            self.sp1 = sp1;
            // 相邻两个槽的通用寄存器成对存（aarch64 的 `stp`）
            let mut i = 0;
            while i < saves.len() {
                let (class, r, slot) = saves[i];
                let v = self.live_in(ctx, &regs, entry, class, r);
                match saves.get(i + 1) {
                    // 同类、相邻槽的成对存（通用寄存器 `stp x`；浮点 `stp d`，由目标的 store_pair 认，认不了就两条）
                    Some(&(c2, r2, slot2)) if c2 == class && slot2 == slot + 8 => {
                        let v2 = self.live_in(ctx, &regs, entry, class, r2);
                        self.isa.store_pair(self.rw, &mut c, v, v2, sp1, slot);
                        i += 2;
                    }
                    _ => {
                        self.isa.store(self.rw, &mut c, v, sp1, slot);
                        i += 1;
                    }
                }
            }
            if let (Some(fp), Some(slot)) = (fp, fp_slot) {
                let fp_in = self.live_in(ctx, &regs, entry, RegClass::Int, regs.fp);
                // 返回地址的槽紧挨在帧指针槽前面时两者成对存（同 LLVM 序言 `stp x29, x30`）：返回地址那条存是
                // save_return_address 先放在入口块开头的，建帧后排在 `add x29` 之后，隔开了配不上对（json 里每次调用多一条）
                let ra_pair = match (self.ra_store, self.ra_slot) {
                    (Some(st), Some(ra)) if ra + 8 == slot && self.ssa().op(st).exists() => self.rw.behaviors().roles().stored_value(self.ssa(), st).map(|v| (st, ra, v)),
                    _ => None,
                };
                match ra_pair {
                    Some((st, ra, v)) => {
                        self.rw.erase(st);
                        self.ra_store = None;
                        self.isa.store_pair(self.rw, &mut c, v, fp_in, sp1, ra);
                    }
                    None => self.isa.store(self.rw, &mut c, fp_in, sp1, slot),
                }
                let new = self.isa.add_const(self.rw, &mut c, sp1, n, regs.fp);
                self.rw.define(fp, new);
            }
            // 调用帧信息（序言之后）：CFA = 序言之后的 sp + 帧大小 + 进入时已压的字节；各寄存器存放处相对 CFA
            let cfa = n + pushed;
            let mut at: Vec<(RegClass, u8, i64)> = saves.iter().map(|&(class, r, slot)| (class, r, slot - cfa)).collect();
            at.extend(fp_slot.map(|slot| (RegClass::Int, regs.fp, slot - cfa)));
            at.extend(regs.lr.zip(self.ra_slot).map(|(lr, slot)| (RegClass::Int, lr, slot - cfa)));
            self.isa.frame_info(self.rw, &mut c, cfa, &at);
        }
        if drop_fp && let Some(fp) = fp {
            let sp1 = self.sp1;
            for &u in &fp_uses {
                let done = self.isa.rebase(self.rw, u, fp, sp1, n, true);
                debug_assert!(done, "前面查过能改");
            }
            self.rw.define(fp, sp1);
        }
        // 先删两端同一寄存器的拷贝：调用结果拷出再拷回返回寄存器（`bl; x0 ← x0; ret`）删掉后调用才紧挨着返回，认得出尾调用
        self.drop_self_copies(ctx);
        self.ret_fixups(ctx, &regs, n, &saves, fp_slot);
        self.sink_cold_edges(ctx);
        self.sink_edge_copies(ctx);
        self.thread_jumps();
        self.tail_dup_ret(ctx);
        Ok(())
    }

    /// 分配后的冷边块外移（同 LLVM MachineBlockPlacement 把只拷贝再跳走的冷边块移出热链）：条件跳转落空到一个只有它一个前驱、
    /// 不止一条 op、以无条件跳转结尾的边块（拆边放的拷贝），而跳转目标正是边块之后的块（热路径每次都跳过它）时，若边块那一侧冷——
    /// 分支权重说它少走，或条件跳转在循环里、边块跳出循环而另一侧留在循环里——就条件取反（跳到边块、落空到之后的块），边块挪到函数末尾
    fn sink_cold_edges(&mut self, ctx: &Context) {
        let roles = self.rw.behaviors().roles();
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        let n = blocks.len();
        if n < 3 {
            return;
        }
        let loops: Vec<(BlockId, BTreeSet<BlockId>)> = {
            let dt = self.rw.dominators(self.region);
            natural_loops(dt.ir().cfg(), &dt)
        };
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
            let w = self.ssa().op(t).data().attr(self.ssa().ctx(), crate::behaviors::WEIGHTS).and_then(|v| Const::ints_of(ctx, v));
            // 错误汇合块：不是循环头，许多条（≥ 4）边经只拷贝的边块汇到这里
            let sink = !loops.iter().any(|(h, _)| *h == dest) && self.ssa().block(dest).preds().iter().filter(|u| self.ssa().op(u.op).parent_block().is_some_and(|b| edge_blocks.contains(&b))).count() >= 4;
            let cold = match w.as_deref() {
                Some(&[taken, fall]) => fall.saturating_mul(16) <= taken,
                _ => loops.iter().any(|(_, l)| l.contains(&x) && l.contains(&next) && !l.contains(&dest)) || sink,
            };
            if !cold || !roles.invert(&mut self.rw.tracked(), t) {
                continue;
            }
            moved.push(e);
        }
        if moved.is_empty() {
            return;
        }
        let mut order: Vec<BlockId> = blocks.iter().copied().filter(|b| !moved.contains(b)).collect();
        order.extend(moved);
        self.rw.reorder_blocks(self.region, &order);
    }

    /// 分配后回边上的拷贝块并进前驱：条件跳转跳到（不是落空到）一个只有它一个前驱、只有拷贝再无条件跳回之前的块（循环头）的边块时，
    /// 拷贝的目标寄存器都不活进条件跳转的另一个后继、条件跳转也不读它们，就把拷贝挪到条件跳转之前、条件跳转直接跳回循环头、边块删掉：
    /// 每圈少一次跳转，出循环那次多做几条拷贝（同 LLVM 把回边的 PHI 拷贝放在循环体末尾）
    fn sink_edge_copies(&mut self, ctx: &Context) {
        let roles = self.rw.behaviors().roles();
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        // 没有边可挪
        if blocks.len() < 2 {
            return;
        }
        let loops = self.rw.loops(self.region);
        let at = |x: BlockId| self.ssa().block(x).index();
        let reg = |v: ValueId| self.isa.reg_of(ctx, self.ssa().value(v).ty()).and_then(|(c, n)| Some((c, n?)));
        // 真的回边：去向是包含前驱的自然循环的头（排在前面的块不一定是循环头）
        let back = |x: BlockId, dest: BlockId| loops.iter().any(|l| l.header == dest && l.contains(x));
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
            if copies.is_empty() || x == e || roles.fall(self.ssa(), t) == Some(i) || roles.fall(self.ssa(), j).is_some() || !self.ssa().op(j).operands().is_empty() || at(dest) > at(x) || !back(x, dest) {
                continue;
            }
            let others: Vec<BlockId> = self.ssa().op(t).successors().iter().enumerate().filter(|&(k, _)| k != i).map(|(_, &b)| b).collect();
            let read: BTreeSet<(RegClass, u8)> = self.ssa().op(t).operands().iter().filter_map(|&v| reg(v)).collect();
            let mut dsts = Vec::new();
            let ok = copies.iter().all(|&c| {
                let r = (roles.copy_src(self.ssa(), c).is_some() && self.ssa().op(c).results().len() == 1).then(|| reg(self.ssa().op(c).results()[0])).flatten();
                r.is_some_and(|r| {
                    dsts.push(r);
                    !read.contains(&r)
                })
            });
            if !ok {
                continue;
            }
            let live = live_by_reg.get_or_insert_with(|| self.regs_live_in(ctx));
            if others.iter().any(|&f| dsts.iter().any(|r| live.get(r).is_some_and(|s| s.contains(&f)))) {
                continue;
            }
            done.push((copies.to_vec(), t, i, dest, e));
        }
        for (copies, t, i, dest, e) in done {
            for c in copies {
                self.rw.move_to(c, mlircontext::At::Before(t));
            }
            self.rw.set_successor(t, i, dest);
            self.rw.erase_blocks(&[e]);
        }
    }

    /// 各物理寄存器活进的块，按寄存器做的活跃分析：块入口活着 = 从这里出发的某条路径上先读后写。调用不算写（只会多算活跃，
    /// 偏保守）
    fn regs_live_in(&self, ctx: &Context) -> BTreeMap<(RegClass, u8), BTreeSet<BlockId>> {
        let reg = |v: ValueId| self.isa.reg_of(ctx, self.ssa().value(v).ty()).and_then(|(c, n)| Some((c, n?)));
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

    /// 分配后把小的返回块复制进以无条件跳转到它的前驱（同 LLVM TailDuplication 对返回块）：返回块只有不超过两条拷贝和返回时，
    /// 前驱末尾的 `b` 换成这几条，省一次跳转；返回块没有前驱了就删掉
    fn tail_dup_ret(&mut self, ctx: &Context) {
        let roles = self.rw.behaviors().roles();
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
                        if let Some((c, Some(n))) = self.isa.reg_of(ctx, self.ssa().value(v).ty()) {
                            last.insert((c, n), v);
                        }
                    }
                }
                // 同一寄存器在 `u` 里的定义可以是另一个宽度（`w1` 对 `x1`：`&str` 的长度一路从字节零扩展来、一路是 64 位立即数）。
                // 返回只是隐式读寄存器，照样改读；拷贝的 operand 带宽度，改不了，这个前驱就不复制，留着跳转
                let mut seen: BTreeSet<ValueId> = BTreeSet::new();
                let narrow = body.iter().any(|&o| {
                    let hit = self.ssa().op(o).operands().iter().any(|&v| {
                        !seen.contains(&v)
                            && matches!(self.isa.reg_of(ctx, self.ssa().value(v).ty()), Some((cl, Some(n)))
                                if last.get(&(cl, n)).is_some_and(|&w| w != v && self.ssa().value(w).ty() != self.ssa().value(v).ty()))
                    });
                    seen.extend(self.ssa().op(o).results().iter().copied());
                    hit
                });
                if narrow {
                    continue;
                }
                let mut map = Mapping::new();
                let mut made: BTreeSet<ValueId> = BTreeSet::new();
                for &o in &ops {
                    let c = self.rw.clone(o, &mut map, At::Before(j));
                    for (k, v) in self.ssa().op(c).operands().to_vec().into_iter().enumerate() {
                        if made.contains(&v) {
                            continue;
                        }
                        if let Some((cl, Some(n))) = self.isa.reg_of(ctx, self.ssa().value(v).ty())
                            && let Some(&w) = last.get(&(cl, n))
                            && w != v
                        {
                            self.rw.set_operand(c, k, w);
                        }
                    }
                    for &v in self.ssa().op(c).results() {
                        made.insert(v);
                        if let Some((cl, Some(n))) = self.isa.reg_of(ctx, self.ssa().value(v).ty()) {
                            last.insert((cl, n), v);
                        }
                    }
                }
                self.rw.erase(j);
            }
            if self.ssa().block(r).preds().is_empty() {
                self.rw.erase_blocks(&[r]);
            }
        }
    }

    /// 只有一条无条件跳转的块（拆边后没有搬运的，如循环回边）：不经落空到它的前驱直接跳到它的目标，没人再到它就删掉
    fn thread_jumps(&mut self) {
        let roles = self.rw.behaviors().roles();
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
                    if preds.len() == 1 && i == 1 && next.is_some() && taken == next && roles.invert(&mut self.rw.tracked(), t) {
                        self.rw.set_successor(t, 0, to);
                        continue;
                    }
                    // 回边（如循环体末尾 `b.eq 出口; b 循环头`）：条件取反直接跳回循环头，本块改成跳出口。每圈少一次跳转，
                    // 只有出循环那一次多走一条 `b`（同 LLVM 把回边放在条件跳转上）
                    if preds.len() == 1 && i == 1 && back && let Some(exit) = taken && roles.invert(&mut self.rw.tracked(), t) {
                        self.rw.set_successor(t, 0, to);
                        self.rw.set_successor(t, 1, b);
                        self.rw.set_successor(j, 0, exit);
                        kept = true;
                        continue;
                    }
                    kept = true;
                } else {
                    self.rw.set_successor(t, i, to);
                }
            }
            if !kept {
                self.rw.erase(j);
                dead.push(b);
                erased[index[&b]] = true;
            }
        }
        self.rw.erase_blocks(&dead);
    }

    /// 分配之后：调用全都紧挨着返回、都能改成尾调用（同 LLVM 的 sibling call）时，返回地址寄存器从没被改写，入口存、返回前读回
    /// 返回地址都删掉，返回直接读入口的返回地址寄存器；它的槽在槽区最末（之后没有溢出槽）时一并收回，常常整个栈帧都不用建。
    /// 分配前照常存（返回地址不跨调用活着），分配后看准了才删，有一处做不成尾调用就保留
    fn drop_ra_save(&mut self, ctx: &Context, regs: &RegFile, entry: BlockId) {
        let (Some(lr), Some(slot), Some(store)) = (regs.lr, self.ra_slot, self.ra_store) else { return };
        let roles = self.rw.behaviors().roles();
        let rets: Vec<OpId> = ops(self.ssa(), self.region).filter(|&o| roles.is_ret(self.ssa(), o)).collect();
        let tails: Vec<Option<OpId>> = rets.iter().map(|&r| self.tail_call_of(r).filter(|&c| self.isa.can_tail_call(self.ssa(), c))).collect();
        if rets.is_empty() || tails.iter().any(Option::is_none) {
            return;
        }
        let calls: Vec<OpId> = ops(self.ssa(), self.region).filter(|&o| roles.is_call(self.ssa(), o)).collect();
        if !calls.iter().all(|c| tails.contains(&Some(*c))) {
            return;
        }
        // 返回地址存进栈后 x30 是可分配的：分配器把别的值放进过 x30（调用写的、返回前读回的不算，它们之后删掉）就得保留存取
        let writes_lr = ops(self.ssa(), self.region).any(|o| !calls.contains(&o) && !self.ra_loads.contains(&o) && self.ssa().op(o).results().iter().any(|&v| self.isa.reg_of(ctx, self.ssa().value(v).ty()) == Some((RegClass::Int, Some(lr)))));
        if writes_lr {
            return;
        }
        let ra = self.live_in(ctx, regs, entry, RegClass::Int, lr);
        for &r in &rets {
            let k = roles.ra_operand(self.ssa(), r);
            self.rw.set_operand(r, k, ra);
        }
        for l in core::mem::take(&mut self.ra_loads) {
            self.rw.erase(l);
        }
        self.rw.erase(store);
        self.ra_slot = None;
        self.ra_store = None;
        if slot + 8 == self.used {
            self.used -= 8;
        }
    }

    /// 返回前：返回地址拷进返回地址寄存器（它可能在要恢复的寄存器里），恢复被调用者保存寄存器、帧指针、sp（帧大小 `n`）
    fn ret_fixups(&mut self, ctx: &Context, regs: &RegFile, n: i64, saves: &[(RegClass, u8, i64)], fp_slot: Option<i64>) {
        let sp1 = self.sp1;
        let roles = self.rw.behaviors().roles();
        let rets: Vec<OpId> = ops(self.ssa(), self.region).filter(|&o| roles.is_ret(self.ssa(), o)).collect();
        for r in rets {
            // 尾调用只在有返回地址寄存器的目标上认（x86 的返回没有返回地址 operand，void 函数的 ret 一个 operand 都没有）
            let tail = regs.lr.and_then(|_| self.tail_call_of(r));
            let mut c = Cursor { at: At::Before(r) };
            if let Some(lr_reg) = regs.lr {
                let k = roles.ra_operand(self.ssa(), r);
                let target = self.ssa().op(r).operands()[k];
                if self.isa.reg_of(ctx, self.ssa().value(target).ty()) != Some((RegClass::Int, Some(lr_reg))) {
                    let ty = self.ssa().value(target).ty();
                    let lr = self.isa.mv(self.rw, &mut c, target, ty, lr_reg);
                    self.rw.set_operand(r, k, lr);
                }
            }
            let mut i = 0;
            while i < saves.len() {
                let (class, reg, slot) = saves[i];
                let ty = phys(ctx, self.isa, regs, class, reg);
                match saves.get(i + 1) {
                    Some(&(c2, r2, slot2)) if c2 == class && slot2 == slot + 8 => {
                        self.isa.load_pair(self.rw, &mut c, ty, sp1, slot, reg, r2);
                        i += 2;
                    }
                    _ => {
                        self.isa.load(self.rw, &mut c, ty, sp1, slot, reg);
                        i += 1;
                    }
                }
            }
            if let Some(slot) = fp_slot {
                let ty = phys(ctx, self.isa, regs, RegClass::Int, regs.fp);
                self.isa.load(self.rw, &mut c, ty, sp1, slot, regs.fp);
            }
            if n != 0 {
                self.isa.add_const(self.rw, &mut c, sp1, n, regs.sp);
            }
            // 尾调用：栈帧拆完之后跳到被调函数，删掉调用与返回
            // 返回地址取 `r` 此刻的第 0 个 operand（读回的或拷回的），跳转隐式读它，免得被当作没人用的拷贝删掉
            if let Some(call) = tail
                && let ra = self.ssa().op(r).operands()[0]
                && self.isa.tail_call(self.rw, &mut c, call, Some(ra))
            {
                self.rw.erase(r);
                self.rw.erase(call);
            }
        }
    }

    /// 返回 `r` 能改成尾调用（同 LLVM 的 sibling call）：本函数没有栈上实参与帧对象，`r` 前面紧挨着一个调用（中间至多是
    /// 读回返回地址的那条），返回的值都是这个调用的结果。给出这个调用
    fn tail_call_of(&self, r: OpId) -> Option<OpId> {
        let ssa = self.ssa();
        if !self.tail_ok || self.rw.behaviors().roles().jumps_away(ssa, r) {
            return None;
        }
        let mut prev = ssa.op(r).prev()?;
        if self.ra_loads.contains(&prev) {
            prev = ssa.op(prev).prev()?;
        }
        if !self.rw.behaviors().roles().is_call(ssa, prev) {
            return None;
        }
        // 第 0 个 operand 是返回地址，其余是返回值
        let rets = ssa.op(r).operands().get(1..).unwrap_or(&[]);
        rets.iter().all(|&v| ssa.value(v).defining_op() == Some(prev)).then_some(prev)
    }

    /// 可重算的值 `d`（结果）的重算链（定义次序，最后是 `d`）：每条都是常量（[`MachineOp::remat`]）或 [`Isa::remat_op`]，
    /// 读的值要么在链上，要么由 [`Isa::remat_op`] 担保（零寄存器）；至多四条（aarch64 的 64 位立即数 movz + 3 movk，同 LLVM
    /// `MOVi64imm` 整个可重新物化；再长的重算代价比读一次栈槽大）
    fn remat_chain(&self, ctx: &Context, d: OpId) -> Option<Vec<OpId>> {
        let roles = self.rw.behaviors().roles();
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
        let class = |o: OpId| self.isa.reg_of(ctx, ssa.value(ssa.op(o).results()[0]).ty()).map(|(c, _)| c);
        let want = class(d)?;
        if chain.iter().any(|&o| class(o) != Some(want)) {
            return None;
        }
        chain.reverse();
        Some(chain)
    }

    /// 在 `c` 处把可重算的 `d`（[`Self::remat_chain`]）重算进物理寄存器 `rd`，代替读栈槽；链上各条的结果都放 `rd`
    fn remat_into(&mut self, ctx: &Context, c: &mut Cursor, d: OpId, rd: u8) -> Option<ValueId> {
        let chain = self.remat_chain(ctx, d)?;
        let mut map = Mapping::default();
        let mut last = None;
        for o in chain {
            let r = self.ssa().op(o).results()[0];
            let ty = self.isa.assign(ctx, self.ssa().value(r).ty(), rd);
            let x = self.rw.clone(o, &mut map, c.at);
            if let At::Start(_) | At::After(_) = c.at {
                c.at = At::After(x);
            }
            let nr = self.ssa().op(x).results()[0];
            let t = ty;
            self.rw.set_type(nr, t);
            map.map_value(r, nr);
            last = Some(nr);
        }
        last
    }

    /// 有调用的函数：返回地址（进入时的返回地址寄存器）在入口存进自己的栈槽，每个返回之前读回返回地址寄存器
    /// （同 LLVM 序言 / 尾声里存取 `x30` / `ra`）。否则它是一个跨调用活着的值，要占一个被调用者保存寄存器，
    /// 那个寄存器又得在序言 / 尾声里存取，还多两次拷贝
    fn save_return_address(&mut self, ctx: &Context, regs: &RegFile, entry: BlockId) {
        let Some(lr) = regs.lr else { return };
        let roles = self.rw.behaviors().roles();
        if !ops(self.ssa(), self.region).any(|o| roles.is_call(self.ssa(), o)) {
            return;
        }
        let rets: Vec<OpId> = ops(self.ssa(), self.region).filter(|&o| roles.is_ret(self.ssa(), o)).collect();
        let ra = match rets.first() {
            Some(&first) => self.ssa().op(first).operands()[roles.ra_operand(self.ssa(), first)],
            // 不返回的函数（以 `panic_fmt` 之类结尾）：展开时也要从栈上找到返回地址（否则展开器读到的返回地址寄存器是本函数里
            // 调用的返回点，在这一帧上原地转圈），出调用帧信息时照样存，只是不用读回
            None if self.isa.unwind_info() => self.live_in(ctx, regs, entry, RegClass::Int, lr),
            None => return,
        };
        if self.isa.reg_of(ctx, self.ssa().value(ra).ty()) != Some((RegClass::Int, Some(lr))) || rets.iter().any(|&r| self.ssa().op(r).operands()[roles.ra_operand(self.ssa(), r)] != ra) {
            return;
        }
        let slot = self.new_slot();
        self.ra_slot = Some(slot);
        let sp1 = self.sp1;
        let mut c = Cursor { at: At::Start(entry) };
        self.isa.store(self.rw, &mut c, ra, sp1, slot);
        if let At::After(o) = c.at {
            self.ra_store = Some(o);
        }
        let ty = self.ssa().value(ra).ty();
        for r in rets {
            let mut c = Cursor { at: At::Before(r) };
            let v = self.isa.load(self.rw, &mut c, ty, sp1, slot, lr);
            let k = roles.ra_operand(self.ssa(), r);
            self.rw.set_operand(r, k, v);
            if let Some(d) = self.ssa().value(v).defining_op() {
                self.ra_loads.push(d);
            }
        }
    }

    /// 源与目标是同一个物理寄存器的拷贝：使用者改用源，拷贝删掉（sp 的除外）
    /// 组元组的合并（同 LLVM 合并 REG_SEQUENCE）：组元组前拷进第 `i` 个单元的输入，只给这次拷贝用、在同一块里定义、
    /// 定义到拷贝之间没有调用也没人读写那个单元时，把定义直接改到那个单元上；拷贝成了自拷贝，由 [`Func::drop_self_copies`] 删掉。
    /// 输入是读改写链（`ext` 起头、一串 `ins` 复用它）时整条链一起改：链上每个值都只给下一环用、同一块、原是虚拟寄存器。
    /// 输入本身（链尾）还有别的用处时（同一块里），查冲突的区间延到它最后一次被用，元组与拷贝的结果读这个单元不算冲突
    /// （元组只被读，单元里一直是这个值）
    fn merge_tuple_inputs(&mut self, ctx: &Context, prog: &Prog, env: &MachineEnv) {
        let roles = self.rw.behaviors().roles();
        let tuples: Vec<OpId> = ops(self.ssa(), self.region).filter(|&t| self.isa.tuple_op(self.ssa(), t) == Some(TupleOp::Make)).collect();
        if tuples.is_empty() {
            return;
        }
        let virt: BTreeSet<ValueId> = prog.virtual_defs().iter().copied().collect();
        for t in tuples {
            for i in 0..self.ssa().op(t).operands().len() {
                let m = self.ssa().op(t).operands()[i];
                let Some(mv) = self.ssa().value(m).defining_op() else { continue };
                let Some(p) = roles.copy_src(self.ssa(), mv) else { continue };
                let Some((base, Some(u))) = self.isa.reg_of(ctx, self.ssa().value(m).ty()) else { continue };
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
                    let ok = (v == p || ssa.value(v).uses().len() == 1) && virt.contains(&v) && matches!(self.isa.reg_of(ctx, ssa.value(v).ty()), Some((c, Some(_))) if c == base);
                    let Some(d) = ssa.value(v).defining_op().filter(|&d| ok && ssa.op(d).parent_block() == Some(b)) else { break };
                    if roles.is_call(ssa, d) || self.isa.tuple_op(ssa, d).is_some() || chain.len() > 64 {
                        break;
                    }
                    chain.push(v);
                    let k = ssa.op(d).results().iter().position(|&r| r == v).expect("v 是 d 的结果");
                    match roles.tied_def(ssa, d).iter().find(|&&(r, _)| r == k) {
                        Some(&(_, q)) => v = ssa.op(d).operands()[q],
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
                        && v != self.ssa().op(t).results()[0]
                        && match self.isa.reg_of(ctx, ssa.value(v).ty()) {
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
                    let ty = self.isa.assign(ctx, self.ssa().value(v).ty(), u);
                    self.rw.set_type(v, ty);
                }
            }
        }
    }

    fn drop_self_copies(&mut self, ctx: &Context) {
        let roles = self.rw.behaviors().roles();
        let mut gone = Vec::new();
        let sp = sp_class(ctx, self.isa);
        let copies: Vec<OpId> = ops(self.ssa(), self.region).filter(|&o| roles.copy_src(self.ssa(), o).is_some()).collect();
        for o in copies {
            let Some(src) = roles.copy_src(self.ssa(), o) else { continue };
            let dst = self.ssa().op(o).results()[0];
            let (Some(a), Some(b)) = (self.isa.reg_of(ctx, self.ssa().value(src).ty()), self.isa.reg_of(ctx, self.ssa().value(dst).ty())) else { continue };
            if a == b && a.1.is_some() && Some(a) != sp {
                self.rw.replace_all_uses(dst, src);
                gone.push(o);
            }
        }
        self.rw.erase_ops(&gone);
    }

    /// 入口块里物理寄存器 `class`/`n` 的 live-in（没有就添一个入口块参数；同一寄存器有几个时取第一个）
    fn live_in(&mut self, ctx: &Context, regs: &RegFile, entry: BlockId, class: RegClass, n: u8) -> ValueId {
        if let Some(&v) = self.ssa().block(entry).args().iter().find(|&&v| self.isa.reg_of(ctx, self.ssa().value(v).ty()) == Some((class, Some(n)))) {
            return v;
        }
        let ty = phys(ctx, self.isa, regs, class, n);
        self.rw.add_arg(entry, ty)
    }

    /// 新的 8 字节槽
    fn new_slot(&mut self) -> i64 {
        let s = self.used;
        self.used += 8;
        s
    }

    /// 调用时栈上的实参：选指令用"`sp_in` 拷到 sp"标出"调用时的 sp"，这里换成序言之后的 `sp`，
    /// 并在槽区最下面留出实参区（取各处最大的偏移）
    fn outgoing_args(&mut self, ctx: &Context, sp_in: ValueId) -> Result<(), String> {
        let roles = self.rw.behaviors().roles();
        let sp = self.isa.regs(ctx, false).sp;
        let ssa = self.ssa();
        let marks: Vec<OpId> = ssa
            .value(sp_in)
            .uses()
            .iter()
            .map(|u| u.op)
            .filter(|&o| roles.copy_src(ssa, o) == Some(sp_in) && self.isa.reg_of(ctx, ssa.value(ssa.op(o).results()[0]).ty()) == Some((RegClass::Int, Some(sp))))
            .collect();
        let mut size = 0i64;
        for m in marks {
            let r = self.ssa().op(m).results()[0];
            for u in self.ssa().value(r).uses() {
                let off = roles.sp_offset(self.ssa(), u.op, r).ok_or_else(|| format!("`{}` 用到调用时的 `sp` 的方式不认识", self.ssa().op(u.op).name()))?;
                size = size.max(off + 8);
            }
            let sp1 = self.sp1;
            self.rw.replace_all_uses(r, sp1);
            self.rw.erase(m);
        }
        self.used = self.used.max((size + 15) / 16 * 16);
        Ok(())
    }

    /// 帧对象占的字节数：`sp_in` 的使用者里最深的负偏移
    fn frame_extent(&self, sp_in: ValueId) -> Result<i64, String> {
        let roles = self.rw.behaviors().roles();
        let mut deepest = 0i64;
        for u in self.ssa().value(sp_in).uses() {
            let off = roles.sp_offset(self.ssa(), u.op, sp_in).ok_or_else(|| format!("`{}` 用到 `sp` 的方式不认识", self.ssa().op(u.op).name()))?;
            deepest = deepest.min(off);
        }
        Ok(-deepest)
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
    fn rewrite(&mut self, ctx: &Context, prog: &Prog, out: &Output, regs: &RegFile, slots: i64, in_regs: &BTreeMap<usize, u8>, env: &MachineEnv) -> Result<BTreeSet<(RegClass, u8)>, String> {
        // 有寄存器元组类：元组值按单元记位置（搬运已由分配器拆成逐个单元的）
        let tupled = !self.isa.tuples().is_empty();
        let mut ends: Vec<Option<State>> = vec![None; prog.num_blocks()];
        // 每块接着哪个前驱的出口状态（先处理的头一个），各出口状态还有几块要接：最后一块拿走，不再复制
        let mut done = vec![false; prog.num_blocks()];
        let (mut from, mut wanted) = (vec![None; prog.num_blocks()], vec![0_u32; prog.num_blocks()]);
        for bi in prog.rpo() {
            from[bi] = prog.preds(bi).iter().map(|p| p.index()).find(|&p| done[p]);
            from[bi].into_iter().for_each(|p: usize| wanted[p] += 1);
            done[bi] = true;
        }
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
                let p = from[bi].ok_or_else(|| format!("块 {bi} 的前驱都还没处理"))?;
                wanted[p] -= 1;
                if wanted[p] == 0 { ends[p].take() } else { ends[p].clone() }.expect("处理完的块有出口状态")
            };
            let mut c = Cursor { at: At::Start(block) };
            for item in out.block_insts_and_edits(prog, unoalloc::Block::new(bi)) {
                match item {
                    InstOrEdit::Edit(Edit::Move { from, to }) => {
                        let (from, to) = (Loc::of(*from)?, Loc::of(*to)?);
                        note(to, &mut saved);
                        self.edit(ctx, prog, &mut st, &mut c, from, to, slots, in_regs, regs)?;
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
                                    let v = if ps.len() > 1 { self.tuple_value(ctx, prog, &mut st, &mut c, vr, l, &ps)? } else { st.value(l, vr)? };
                                    let o = op.expect("真指令");
                                    if self.ssa().op(o).operands()[i] != v {
                                        self.rw.set_operand(o, i, v);
                                    }
                                }
                                Slot::Def(..) => {}
                            }
                        }
                        // 重复的 operand 跟头一次出现的那个
                        if let Some(o) = op {
                            for &(i, first) in prog.dups(inst) {
                                let v = self.ssa().op(o).operands()[first];
                                if self.ssa().op(o).operands()[i] != v {
                                    self.rw.set_operand(o, i, v);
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
                                let v = self.ssa().op(o).operands()[i];
                                if self.isa.reg_of(ctx, self.ssa().value(v).ty()).and_then(|r| r.1) != Some(want) {
                                    let whole = prog.slots(inst).iter().find_map(|s| match *s {
                                        Slot::Use(k, vr) if k == i => Some(prog.value(vr)),
                                        _ => None,
                                    });
                                    let ty = self.ssa().value(whole.unwrap_or(v)).ty();
                                    let m = self.isa.mv(self.rw, &mut c, v, ty, want);
                                    self.rw.set_operand(o, i, m);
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
                            let r = self.ssa().op(o).results()[i];
                            let ps = if tupled { pieces(env, vr.class(), l) } else { Vec::new() };
                            if ps.len() > 1 {
                                // 元组：各单元都记上
                                let t = self.isa.assign(ctx, self.ssa().value(r).ty(), n);
                                self.rw.set_type(r, t);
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
                                    let tuple = self.ssa().op(o).operands()[0];
                                    let Some((tc, Some(first))) = self.isa.reg_of(ctx, self.ssa().value(tuple).ty()) else {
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
                                    let t = self.isa.assign(ctx, self.ssa().value(r).ty(), u);
                                    self.rw.set_type(r, t);
                                    after.push((r, l, vr));
                                }
                                _ => {
                                    let t = self.isa.assign(ctx, self.ssa().value(r).ty(), n);
                                    self.rw.set_type(r, t);
                                    st.at.insert(l, Held { vregs: vec![vr], value: Some(r), part: None });
                                }
                            }
                        }
                        if let Some(o) = op {
                            c.at = At::After(o);
                        }
                        for (r, l, vr) in after {
                            let Loc::Reg(_, n) = l else { unreachable!() };
                            let ty = self.ssa().value(r).ty();
                            let m = self.isa.mv(self.rw, &mut c, r, ty, n);
                            st.at.insert(l, Held { vregs: vec![vr], value: Some(m), part: None });
                        }
                    }
                }
            }
            ends[bi] = (wanted[bi] > 0).then_some(st);
        }
        Ok(saved)
    }

    /// unoalloc 的一次搬运：寄存器间拷贝、读栈槽、写栈槽（`in_regs` 里的槽是另一类的寄存器，跨类拷贝）
    #[allow(clippy::too_many_arguments)]
    fn edit(&mut self, ctx: &Context, prog: &Prog, st: &mut State, c: &mut Cursor, from: Loc, to: Loc, slots: i64, in_regs: &BTreeMap<usize, u8>, regs: &RegFile) -> Result<(), String> {
        let mut held = st.at.get(&from).cloned().ok_or_else(|| format!("搬运的源 {from:?} 里什么都没有"))?;
        // 元组就位在这里的一个单元单独搬：先就位地取出这个单元
        if let Some(p) = held.part
            && p.whole
        {
            let piece = self.isa.tuple_get(self.rw, c, held.value.expect("寄存器里有值"), p.index);
            held.value = Some(piece);
            held.part = Some(Part { whole: false, ..p });
            st.at.insert(from, held.clone());
        }
        let sp1 = self.sp1;
        // 共用这个位置的值里最宽的（同宽取头一个）：块参数比跳转实参宽时按块参数搬满
        let widest = held.vregs.iter().map(|&vr| prog.value(vr)).fold(None, |best: Option<ValueId>, v| match best {
            Some(b) if self.isa.reg_bytes(ctx, self.ssa().value(v).ty()) <= self.isa.reg_bytes(ctx, self.ssa().value(b).ty()) => Some(b),
            _ => Some(v),
        });
        let value = match (from, to) {
            (Loc::Reg(..), Loc::Reg(_, n)) => {
                let src = held.value.expect("寄存器里有值");
                let ty = self.ssa().value(widest.filter(|_| held.part.is_none()).unwrap_or(src)).ty();
                Some(self.isa.mv(self.rw, c, src, ty, n))
            }
            (Loc::Slot(s), Loc::Reg(_, n)) if in_regs.contains_key(&s) => {
                let ty = self.isa.assign(ctx, self.ssa().value(prog.value(held.vregs[0])).ty(), n);
                Some(self.isa.cross_mv(self.rw, c, held.value.expect("寄存器里有值"), ty, n))
            }
            (Loc::Reg(..), Loc::Slot(s)) if in_regs.contains_key(&s) => {
                let class = self.isa.spill_class().expect("有改放进寄存器的槽");
                let n = in_regs[&s];
                let ty = phys(ctx, self.isa, regs, class, n);
                Some(self.isa.cross_mv(self.rw, c, held.value.expect("寄存器里有值"), ty, n))
            }
            (Loc::Slot(s), Loc::Reg(_, n)) if held.part.is_some() => {
                let ty = self.isa.tuple_part_ty(ctx, self.ssa().value(prog.value(held.vregs[0])).ty(), n);
                Some(self.isa.load(self.rw, c, ty, sp1, slots + 8 * s as i64, n))
            }
            (Loc::Slot(s), Loc::Reg(_, n)) => {
                let v = widest.ok_or_else(|| format!("栈槽 {s} 里没有值"))?;
                // 读回可重算的值（常量、表地址：几条不访存的指令，[`Func::remat_chain`]）时在用处重算、不读栈槽（同 LLVM
                // InlineSpiller::reMaterializeFor；x86 div32_const 的魔数 movabs、deflate decompress_fast 的 adrp 表地址溢出进栈、
                // 环里每圈读回）
                let remat = if held.vregs.len() == 1
                    && let Some(d) = self.ssa().value(v).defining_op()
                {
                    self.remat_into(ctx, c, d, n)
                } else {
                    None
                };
                match remat {
                    Some(r) => Some(r),
                    None => {
                        let ty = self.isa.assign(ctx, self.ssa().value(v).ty(), n);
                        Some(self.isa.load(self.rw, c, ty, sp1, slots + 8 * s as i64, n))
                    }
                }
            }
            (Loc::Reg(..), Loc::Slot(s)) => {
                self.isa.spill(self.rw, c, held.value.expect("寄存器里有值"), sp1, slots + 8 * s as i64);
                None
            }
            (Loc::Slot(_), Loc::Slot(_)) => return Err(String::from("unoalloc 给了栈槽到栈槽的搬运")),
        };
        st.at.insert(to, Held { vregs: held.vregs, value, part: held.part });
        Ok(())
    }

    /// 元组 vreg `vr` 在寄存器 `l`（各单元 `ps`）里的值：各单元还是原来那个就位的元组时直接用它，否则就位地重组一个
    fn tuple_value(&mut self, ctx: &Context, prog: &Prog, st: &mut State, c: &mut Cursor, vr: VReg, l: Loc, ps: &[Loc]) -> Result<ValueId, String> {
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
            parts.push(if h.part.is_some_and(|p| p.whole) { self.isa.tuple_get(self.rw, c, v, j as u8) } else { v });
        }
        let Loc::Reg(_, n) = l else { return Err(String::from("元组不在寄存器里")) };
        let ty = self.isa.assign(ctx, self.ssa().value(prog.value(vr)).ty(), n);
        let t = self.isa.tuple_make(self.rw, c, &parts, ty);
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
                if self.rw.behaviors().branch().operands(self.ssa(), t, i).is_some_and(|a| !a.is_empty()) && !self.rw.set_branch_operands(t, i, Vec::new()) {
                    return Err(format!("改不了 `{}` 传给后继的实参", self.ssa().op(t).name()));
                }
            }
        }
        for &b in &blocks[1..] {
            let args = self.ssa().block(b).args();
            if let Some(&a) = args.iter().rev().find(|&&a| self.ssa().value(a).has_uses()) {
                return Err(format!("块参数 {a:?}（{:?}）还有使用者", prog.vreg(a)));
            }
            let all: Vec<usize> = (0..args.len()).collect();
            if !all.is_empty() {
                self.rw.erase_block_args(b, &all);
            }
        }
        Ok(())
    }

    /// 没人用（跳转实参也算用）的结果写"丢弃"寄存器（只限原来是虚拟寄存器的结果）
    fn sink(&mut self, ctx: &Context, prog: &Prog, regs: &RegFile) {
        for &r in prog.virtual_defs() {
            if self.ssa().value(r).has_uses() {
                continue;
            }
            let Some((class, _)) = self.isa.reg_of(ctx, self.ssa().value(r).ty()) else { continue };
            if let Some(z) = regs.class(class).and_then(|k| k.sink) {
                let t = self.isa.assign(ctx, self.ssa().value(r).ty(), z);
                self.rw.set_type(r, t);
            }
        }
    }
}

/// 类 `class` 的物理寄存器 `n` 的类型（取该类的缺省类型）
fn phys(ctx: &Context, isa: &impl Isa, regs: &RegFile, class: RegClass, n: u8) -> Ty {
    let k = regs.class(class).expect("寄存器表里有这一类");
    isa.assign(ctx, k.ty, n)
}

/// `RegClass::index` 的反过来
fn class_of(c: u8) -> RegClass {
    RegClass::new(c)
}

/// 函数里的 op，按块的次序；边走边改 IR 的先收成列表
pub(super) fn ops<'s>(ssa: &'s StaticSingleAssignment<'_>, region: RegionId) -> impl Iterator<Item = OpId> + 's {
    ssa.region(region).blocks().iter().flat_map(|&b| ssa.block(b).ops())
}

/// 第 2 步：多后继的跳转里，带实参的边与通往多前驱块（入口块算多一个前驱）的边拆出一个块
pub(super) fn split_edges<I: Isa>(rw: &mut PassRewriter<'_, '_>, isa: &I, region: RegionId) -> Result<(), String> {
    let (roles, branches) = (rw.behaviors().roles(), rw.behaviors().branch());
    let blocks = rw.ssa().region(region).blocks().to_vec();
    // 当前块在 region 里的位置：原序号加上已插在它前面的新块数（落空边的新块紧插在各自的块之后，别的放在末尾）
    let mut inserted = 0usize;
    let mut preds: BTreeMap<BlockId, usize> = BTreeMap::new();
    preds.insert(blocks[0], 1);
    for &b in &blocks {
        let Some(t) = rw.ssa().block(b).ops().last() else { continue };
        for &s in rw.ssa().op(t).successors() {
            *preds.entry(s).or_default() += 1;
        }
    }
    for (pos, b) in blocks.into_iter().enumerate() {
        let Some(t) = rw.ssa().block(b).ops().last() else { continue };
        let succs = rw.ssa().op(t).successors().to_vec();
        if succs.len() < 2 {
            continue;
        }
        let fall = roles.fall(rw.ssa(), t);
        for (i, &s) in succs.iter().enumerate() {
            let args = branches.operands(rw.ssa(), t, i);
            let has_args = args.as_ref().is_none_or(|a| !a.is_empty());
            if !has_args && preds.get(&s).copied().unwrap_or(0) < 2 {
                continue;
            }
            let args = args.ok_or_else(|| format!("`{}` 给后继传参的方式不认识", rw.ssa().op(t).name()))?;
            // 落空的后继须紧跟在后：新块插在本块之后，再落空到原来的后继；其余新块放在函数末尾
            let e = if fall == Some(i) {
                let at = pos + inserted;
                debug_assert_eq!(rw.ssa().region(region).blocks().get(at), Some(&b));
                inserted += 1;
                rw.insert_block(region, at + 1)
            } else {
                rw.add_block(region)
            };
            let mut c = Cursor { at: At::End(e) };
            isa.jump(rw, &mut c, s, fall == Some(i));
            let j = rw.ssa().block(e).ops().last().expect("刚放的跳转");
            if !rw.set_branch_operands(j, 0, args) || !rw.set_branch_operands(t, i, Vec::new()) {
                return Err(format!("改不了 `{}` 传给后继的实参", rw.ssa().op(t).name()));
            }
            rw.set_successor(t, i, e);
        }
    }
    Ok(())
}
