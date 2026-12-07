//! 寄存器分配（线性扫描）与栈帧的通用部分，不是 pass。各目标（`riscv_regalloc.rs`、`aarch64_regalloc.rs`）
//! 只描述机器（[`Machine`]：寄存器类、可分配的寄存器、拷贝 / 读写栈槽 / 调整栈指针怎么出指令、哪些 op 是调用、
//! 返回、跳转），步骤都在这里，跑在选指令之后。
//!
//! 对每个有函数体的 `func.func`：
//! 1. 目标自己的预处理（[`Machine::prepare`]，如 riscv 的 `auipc` 重算）。
//! 2. 物理寄存器的值若跨块使用、或定义与使用之间被覆盖（同一寄存器再被定义，或经过调用而寄存器是调用者保存的），
//!    定义后马上拷进一个虚拟寄存器（[`Machine::keep_physical`] 的除外：零寄存器、没有调用时的返回地址等；进入时的 sp 也除外）。
//!    之后物理寄存器的值都是块内的短区间。
//! 3. 带实参的条件跳转边拆出一个块（[`Machine::split_arg_edges`]），块参数只经无条件跳转 / 落空传。
//! 4. 线性扫描：按块的次序给 op 编号（使用在 `2i`，定义在 `2i+1`），迭代求各块入口 / 出口活跃的虚拟值，
//!    每个虚拟值的区间取外包（定义、使用、活跃的块边界）。区间按起点排序依次分配：
//!    - 与物理寄存器值的区间（实参、返回值、调用的隐式定义等）重叠的寄存器不能用；
//!    - 跨过调用的只用被调用者保存的，否则先用调用者保存的；
//!    - 拷贝的两端尽量同一个寄存器；
//!    - 没有空闲寄存器时，溢出活跃区间里终点最远的（比当前的远才换），溢出的值整个生命期在栈槽里：
//!      用前读进临时寄存器，定义后从临时寄存器存回；
//!    - 没人用的结果可直接写"丢弃"寄存器（[`Machine::sink`]，如 riscv 的 `x0`）。
//! 5. 分支传参：在无条件跳转 / 落空前做并行拷贝（先存进溢出的形参，再寄存器间移动、成环时借临时寄存器，
//!    最后从栈槽读进寄存器），实参换成落在形参寄存器里的值；溢出的形参删掉。
//! 6. 栈帧（`N` 为 16 的倍数，`sp1 = sp_in - N`）：`[sp1, sp1 + O)` 是调用时栈上实参区（选指令用"sp 拷到 sp"
//!    标出"调用时的 sp"），之后是溢出槽、用到的被调用者保存寄存器与调用方的帧指针；`[sp_in - A, sp_in)` 是选指令放好的
//!    帧对象（`sp_in - 偏移`）。函数里用到 `sp_in` 的地方（帧对象、栈上传进来的实参）换成帧指针 `fp = sp_in`；
//!    返回前把返回地址拷进返回地址寄存器，恢复被调用者保存寄存器、帧指针与 sp。没用到 `sp_in` 就不用帧指针。

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Debug;

use mlircontext::{BlockId, FunctionType, IntoStatic, Op, OpId, RegionId, Type, ValueId};
use mlirformat::dialects::func;
use mlirformat::{At, Dialects, SsaCfg};

/// 往 `at` 处依次插 op：`Before` 一直插在那个 op 前，其余插在上一个插入的 op 后
pub(super) struct Cursor {
    pub(super) at: At,
}

/// 改 IR 用的上下文
pub(super) struct Cx<'s, 'a> {
    pub(super) ssa: &'s mut SsaCfg<'a>,
    dialects: &'s Dialects,
}

impl<'a> Cx<'_, 'a> {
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
        self.ssa.op_ref(o).result(0)
    }
}

/// 目标机器的描述
pub(super) trait Machine {
    /// 寄存器类
    type Class: Copy + Ord + Eq + Debug;
    /// 通用寄存器类（sp、帧指针、返回地址所在的类）
    const GPR: Self::Class;
    /// 栈指针、帧指针、返回地址寄存器的编号
    const SP: u8;
    const FP: u8;
    const LR: u8;

    /// 值的寄存器：类与物理编号（`None` 为虚拟）；不是寄存器为 `None`
    fn reg_of(t: &Type<'_>) -> Option<(Self::Class, Option<u8>)>;
    /// 把寄存器类型 `t` 换成物理寄存器 `n`（保留位宽等其余信息）
    fn assign(t: &Type<'_>, n: u8) -> Type<'static>;
    /// 类 `class` 的物理寄存器 `n` 的类型（用于 live-in 等：取该类的缺省宽度）
    fn phys(class: Self::Class, n: u8) -> Type<'static>;
    /// 调用会覆盖的寄存器
    fn caller_saved(class: Self::Class, n: u8) -> bool;
    /// 可分配的寄存器：调用者保存的（先用）与被调用者保存的；帧指针只在 `with_fp` 时可分配
    fn pool(class: Self::Class, with_fp: bool) -> (Vec<u8>, Vec<u8>);
    /// 溢出值用的临时寄存器（至少 3 个）
    fn scratch(class: Self::Class) -> &'static [u8];
    /// 没人用的结果可写的寄存器
    fn sink(class: Self::Class) -> Option<u8>;
    /// 不必拷进虚拟寄存器的物理寄存器值（零寄存器、没有调用时的返回地址等）
    fn keep_physical(class: Self::Class, n: u8, has_calls: bool) -> bool;

    /// `op` 若是寄存器拷贝，它的源
    fn copy_src(ssa: &SsaCfg<'_>, op: OpId) -> Option<ValueId>;
    /// `op` 的第 0 个结果与第几个 operand 必须同一个寄存器（读改写，如 aarch64 `movk`）
    fn tied(_ssa: &SsaCfg<'_>, _op: OpId) -> Option<usize> {
        None
    }
    fn is_call(ssa: &SsaCfg<'_>, op: OpId) -> bool;
    /// 返回指令：第 0 个 operand 是返回地址
    fn is_ret(ssa: &SsaCfg<'_>, op: OpId) -> bool;
    /// 无条件跳转 / 落空：（目标，实参）
    fn jump(ssa: &SsaCfg<'_>, op: OpId) -> Option<(BlockId, Vec<ValueId>)>;
    /// 改无条件跳转 / 落空 `op` 的实参
    fn set_jump_args(ssa: &mut SsaCfg<'_>, op: OpId, args: Vec<ValueId>) -> Result<(), String>;
    /// 用到 `sp`（值 `sp`）的访存 / 加法 `op` 相对 `sp` 的常量偏移；不认识为 `None`
    fn sp_offset(ssa: &SsaCfg<'_>, op: OpId, sp: ValueId) -> Option<i64>;

    /// 预处理（第 1 步）
    fn prepare(_cx: &mut Cx<'_, '_>, _region: RegionId) {}
    /// 带实参的条件跳转边拆出块（第 3 步）
    fn split_arg_edges(cx: &mut Cx<'_, '_>, region: RegionId) -> Result<(), String>;

    /// 物理寄存器间的拷贝：寄存器 `dst` = `src`（类型同 `src`）
    fn mv(cx: &mut Cx<'_, '_>, c: &mut Cursor, src: ValueId, dst: u8) -> ValueId;
    /// 把 `src` 拷进类型为 `ty` 的新值（虚拟寄存器）
    fn copy_virt(cx: &mut Cx<'_, '_>, c: &mut Cursor, src: ValueId) -> ValueId;
    /// 从 `base + off` 读出类型为 `ty` 的值到寄存器 `rd`（`None` 为虚拟）
    fn load(cx: &mut Cx<'_, '_>, c: &mut Cursor, ty: &Type<'_>, base: ValueId, off: i64, rd: Option<u8>) -> ValueId;
    /// 把 `v` 存到 `base + off`（8 字节的槽）
    fn store(cx: &mut Cx<'_, '_>, c: &mut Cursor, v: ValueId, base: ValueId, off: i64);
    /// 通用寄存器 `rd = base + v`（`base` 是 sp 或帧指针等；`v` 可为负，可放不进立即数）
    fn add_const(cx: &mut Cx<'_, '_>, c: &mut Cursor, base: ValueId, v: i64, rd: u8) -> ValueId;
}

/// 跑在 `op` 里每个有函数体的 `func.func` 上；入口块添了 live-in 参数时签名跟着改
pub(super) fn run<M: Machine>(ssa: &mut SsaCfg<'_>, dialects: &Dialects, op: OpId) -> Result<(), String> {
    let funcs: Vec<OpId> = ssa.op_ref(op).preorder().filter(|&o| ssa.op_ref(o).name() == "func.func").collect();
    for f in funcs {
        let r = ssa.op_ref(f).region(0);
        if ssa.region_ref(r).blocks().is_empty() {
            continue;
        }
        Func::<M>::new(ssa, dialects, r).run()?;
        let entry = ssa.region_ref(r).blocks()[0];
        let inputs: Vec<Type<'static>> = ssa.block(entry).args().iter().map(|&a| ssa.value(a).ty().clone().into_static()).collect();
        if let Some(mut func) = ssa.op_ref(f).get::<func::FuncOp>() {
            func.function_type = Type::Function(Box::new(FunctionType { inputs, results: Vec::new() }));
            ssa.op_mut(f).update(&func).map_err(|e| format!("{e:?}"))?;
        }
    }
    Ok(())
}

/// 值放在哪
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Loc {
    Reg(u8),
    Slot(i64),
}

/// 一个虚拟值的区间（外包）
struct Interval<C> {
    v: ValueId,
    class: C,
    start: u32,
    end: u32,
    /// 区间里有调用
    cross: bool,
}

/// 并行拷贝里一次寄存器间的移动
struct Move<C> {
    /// 第几个形参
    k: usize,
    class: C,
    dst: u8,
    src: ValueId,
    src_reg: u8,
}

/// 一个函数的分配
struct Func<'s, 'a, M: Machine> {
    cx: Cx<'s, 'a>,
    region: RegionId,
    /// 溢出后 `sp` 的值（先用占位值，帧大小定了再建）
    sp1: ValueId,
    /// 虚拟值放在哪
    locs: BTreeMap<ValueId, Loc>,
    /// 槽区已用的字节数
    used: i64,
    _m: core::marker::PhantomData<fn() -> M>,
}

impl<'s, 'a, M: Machine> Func<'s, 'a, M> {
    fn new(ssa: &'s mut SsaCfg<'a>, dialects: &'s Dialects, region: RegionId) -> Self {
        let sp1 = ssa.forward(M::phys(M::GPR, M::SP));
        Self { cx: Cx { ssa, dialects }, region, sp1, locs: BTreeMap::new(), used: 0, _m: core::marker::PhantomData }
    }

    fn ssa(&self) -> &SsaCfg<'a> {
        self.cx.ssa
    }

    fn run(mut self) -> Result<(), String> {
        let entry = self.ssa().region_ref(self.region).blocks()[0];
        let sp_in = self.live_in(entry, M::GPR, M::SP);
        self.outgoing_args(sp_in)?;
        M::prepare(&mut self.cx, self.region);
        self.localize_physical(entry, sp_in);
        let frame = self.frame_extent(sp_in)?;
        // 帧对象、栈上传进来的实参经帧指针访问（先用占位值，序言里定义）
        let fp = self.ssa().value(sp_in).has_uses().then(|| {
            let fp = self.cx.ssa.forward(M::phys(M::GPR, M::FP));
            self.cx.ssa.value_mut(sp_in).replace_all_uses(fp);
            fp
        });
        M::split_arg_edges(&mut self.cx, self.region)?;
        let saved = self.allocate(fp.is_none());
        for (&v, &l) in &self.locs {
            if let Loc::Reg(n) = l {
                let t = M::assign(self.cx.ssa.value(v).ty(), n);
                self.cx.ssa.value_mut(v).set_ty(t);
            }
        }
        self.spill_code()?;
        self.tie()?;
        self.pass_args()?;

        // 帧：溢出槽 + 被调用者保存寄存器 + 调用方的帧指针 + 帧对象
        let mut saves: Vec<(M::Class, u8, i64)> = Vec::new();
        for (class, n) in saved {
            saves.push((class, n, self.new_slot()));
        }
        let fp_slot = fp.map(|_| self.new_slot());
        let n = (self.used + frame + 15) / 16 * 16;
        let mut c = Cursor { at: At::Start(entry) };
        if n == 0 {
            self.cx.ssa.value_mut(self.sp1).define(sp_in);
            self.sp1 = sp_in;
        } else {
            let sp1 = M::add_const(&mut self.cx, &mut c, sp_in, -n, M::SP);
            self.cx.ssa.value_mut(self.sp1).define(sp1);
            self.sp1 = sp1;
            for &(class, r, slot) in &saves {
                let v = self.live_in(entry, class, r);
                M::store(&mut self.cx, &mut c, v, sp1, slot);
            }
            if let (Some(fp), Some(slot)) = (fp, fp_slot) {
                let fp_in = self.live_in(entry, M::GPR, M::FP);
                M::store(&mut self.cx, &mut c, fp_in, sp1, slot);
                let new = M::add_const(&mut self.cx, &mut c, sp1, n, M::FP);
                self.cx.ssa.value_mut(fp).define(new);
            }
        }
        self.ret_fixups(n, &saves, fp_slot);
        self.drop_self_copies();
        Ok(())
    }

    /// 返回前：返回地址拷进返回地址寄存器（它可能在要恢复的寄存器里），恢复被调用者保存寄存器、帧指针、sp（帧大小 `n`）
    fn ret_fixups(&mut self, n: i64, saves: &[(M::Class, u8, i64)], fp_slot: Option<i64>) {
        let sp1 = self.sp1;
        let rets: Vec<OpId> = self.ops().into_iter().filter(|&o| M::is_ret(self.ssa(), o)).collect();
        for r in rets {
            let mut c = Cursor { at: At::Before(r) };
            let target = self.ssa().op_ref(r).operand(0);
            if M::reg_of(self.ssa().value(target).ty()) != Some((M::GPR, Some(M::LR))) {
                let lr = M::mv(&mut self.cx, &mut c, target, M::LR);
                self.cx.ssa.op_mut(r).set_operand(0, lr);
            }
            for &(class, reg, slot) in saves {
                let ty = M::phys(class, reg);
                M::load(&mut self.cx, &mut c, &ty, sp1, slot, Some(reg));
            }
            if let Some(slot) = fp_slot {
                let ty = M::phys(M::GPR, M::FP);
                M::load(&mut self.cx, &mut c, &ty, sp1, slot, Some(M::FP));
            }
            if n != 0 {
                M::add_const(&mut self.cx, &mut c, sp1, n, M::SP);
            }
        }
    }

    /// 源与目标是同一个物理寄存器的拷贝：使用者改用源，拷贝删掉
    fn drop_self_copies(&mut self) {
        for o in self.ops() {
            let Some(src) = M::copy_src(self.ssa(), o) else { continue };
            let dst = self.ssa().op_ref(o).result(0);
            let (Some(a), Some(b)) = (M::reg_of(self.ssa().value(src).ty()), M::reg_of(self.ssa().value(dst).ty())) else { continue };
            if a == b && a.1.is_some() && (a.0, a.1) != (M::GPR, Some(M::SP)) {
                self.cx.ssa.value_mut(dst).replace_all_uses(src);
                self.cx.ssa.op_mut(o).erase();
            }
        }
    }

    /// 函数里的 op，按块的次序
    fn ops(&self) -> Vec<OpId> {
        let ssa = self.ssa();
        ssa.region_ref(self.region).blocks().iter().flat_map(|&b| ssa.block(b).ops()).collect()
    }

    /// 入口块里物理寄存器 `class`/`n` 的 live-in（没有就添一个入口块参数；同一寄存器有几个时取第一个）
    fn live_in(&mut self, entry: BlockId, class: M::Class, n: u8) -> ValueId {
        if let Some(&v) = self.ssa().block(entry).args().iter().find(|&&v| M::reg_of(self.ssa().value(v).ty()) == Some((class, Some(n)))) {
            return v;
        }
        self.cx.ssa.block_mut(entry).add_arg(M::phys(class, n), None)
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
        let ssa = self.ssa();
        let marks: Vec<OpId> = ssa
            .value(sp_in)
            .uses()
            .iter()
            .map(|u| u.op)
            .filter(|&o| M::copy_src(ssa, o) == Some(sp_in) && M::reg_of(ssa.value(ssa.op_ref(o).result(0)).ty()) == Some((M::GPR, Some(M::SP))))
            .collect();
        let mut size = 0i64;
        for m in marks {
            let r = self.ssa().op_ref(m).result(0);
            for u in self.ssa().value(r).uses() {
                let off = M::sp_offset(self.ssa(), u.op, r).ok_or_else(|| format!("`{}` 用到调用时的 `sp` 的方式不认识", self.ssa().op_ref(u.op).name()))?;
                size = size.max(off + 8);
            }
            let sp1 = self.sp1;
            self.cx.ssa.value_mut(r).replace_all_uses(sp1);
            self.cx.ssa.op_mut(m).erase();
        }
        self.used = self.used.max((size + 15) / 16 * 16);
        Ok(())
    }

    /// 第 2 步：活得不够"局部"的物理寄存器值拷进虚拟寄存器
    fn localize_physical(&mut self, entry: BlockId, sp_in: ValueId) {
        let mut defs: Vec<(ValueId, BlockId, Option<OpId>)> = Vec::new();
        for &a in self.ssa().block(entry).args() {
            defs.push((a, entry, None));
        }
        for b in self.ssa().region_ref(self.region).blocks().to_vec() {
            for o in self.ssa().block(b).ops() {
                for &r in self.ssa().op_ref(o).results() {
                    defs.push((r, b, Some(o)));
                }
            }
        }
        let calls = self.ops().into_iter().any(|o| M::is_call(self.ssa(), o));
        for (v, b, def) in defs {
            let Some((class, Some(n))) = M::reg_of(self.ssa().value(v).ty()) else { continue };
            if v == sp_in || M::keep_physical(class, n, calls) || !self.ssa().value(v).has_uses() || self.is_local(v, b, def, class, n) {
                continue;
            }
            let mut c = Cursor { at: def.map_or(At::Start(b), At::After) };
            let nv = M::copy_virt(&mut self.cx, &mut c, v);
            let copy = self.ssa().value(nv).defining_op().expect("刚建的拷贝");
            self.cx.ssa.value_mut(v).replace_uses_if(nv, |u| u.op != copy);
        }
    }

    /// 物理寄存器 `class`/`n` 的值 `v`（在块 `b` 里由 `def` 定义，`None` 为块参数）的使用都在 `b` 里、且其间没被覆盖
    fn is_local(&self, v: ValueId, b: BlockId, def: Option<OpId>, class: M::Class, n: u8) -> bool {
        let ssa = self.ssa();
        let users: Vec<OpId> = ssa.value(v).uses().iter().map(|u| u.op).collect();
        if users.iter().any(|&u| ssa.op_ref(u).parent_block() != Some(b)) {
            return false;
        }
        let mut cur = match def {
            Some(d) => ssa.op_ref(d).next(),
            None => ssa.block(b).first_op(),
        };
        let mut left = users.len();
        while let Some(o) = cur {
            left -= users.iter().filter(|&&u| u == o).count();
            if left == 0 {
                return true;
            }
            if M::is_call(ssa, o) && M::caller_saved(class, n) {
                return false;
            }
            if ssa.op_ref(o).results().iter().any(|&r| M::reg_of(ssa.value(r).ty()) == Some((class, Some(n)))) {
                return false;
            }
            cur = ssa.op_ref(o).next();
        }
        false
    }

    /// 帧对象占的字节数：`sp_in` 的使用者里最深的负偏移
    fn frame_extent(&self, sp_in: ValueId) -> Result<i64, String> {
        let mut deepest = 0i64;
        for u in self.ssa().value(sp_in).uses() {
            let off = M::sp_offset(self.ssa(), u.op, sp_in).ok_or_else(|| format!("`{}` 用到 `sp` 的方式不认识", self.ssa().op_ref(u.op).name()))?;
            deepest = deepest.min(off);
        }
        Ok(-deepest)
    }

    /// 第 4 步：线性扫描。结果记进 `locs`；返回用到的被调用者保存寄存器
    fn allocate(&mut self, with_fp: bool) -> BTreeSet<(M::Class, u8)> {
        let ssa = self.ssa();
        let blocks = ssa.region_ref(self.region).blocks().to_vec();
        // 编号
        let mut index: BTreeMap<OpId, u32> = BTreeMap::new();
        let mut range: Vec<(u32, u32)> = Vec::with_capacity(blocks.len());
        let mut i = 0u32;
        for &b in &blocks {
            let first = i;
            for o in ssa.block(b).ops() {
                index.insert(o, i);
                i += 1;
            }
            range.push((2 * first, (2 * i).max(2 * first + 1) - 1));
        }
        let bindex: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(k, &b)| (b, k)).collect();
        // 虚拟值
        let virt = |v: ValueId| matches!(M::reg_of(ssa.value(v).ty()), Some((_, None)));
        let mut vals: Vec<ValueId> = Vec::new();
        for &b in &blocks[1..] {
            vals.extend(ssa.block(b).args().iter().copied().filter(|&a| virt(a)));
        }
        for &b in &blocks {
            for o in ssa.block(b).ops() {
                vals.extend(ssa.op_ref(o).results().iter().copied().filter(|&r| virt(r)));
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
            for a in ssa.block(b).args() {
                if let Some(&x) = vid.get(a) {
                    set(&mut kill[k], x);
                }
            }
            for o in ssa.block(b).ops() {
                for v in ssa.op_ref(o).operands() {
                    if let Some(&x) = vid.get(v)
                        && !has(&kill[k], x)
                    {
                        set(&mut gen_[k], x);
                    }
                }
                for r in ssa.op_ref(o).results() {
                    if let Some(&x) = vid.get(r) {
                        set(&mut kill[k], x);
                    }
                }
            }
            if let Some(t) = ssa.block(b).ops().last() {
                succ[k] = ssa.op_ref(t).successors().iter().filter_map(|s| bindex.get(s).copied()).collect();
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
        let mut fixed: Vec<(M::Class, u8, u32, u32)> = Vec::new();
        let mut fix = |v: ValueId, def: u32| {
            if let Some((class, Some(n))) = M::reg_of(ssa.value(v).ty()) {
                let last = ssa.value(v).uses().iter().filter_map(|u| index.get(&u.op)).map(|&i| 2 * i).max().unwrap_or(def).max(def);
                fixed.push((class, n, def, last));
            }
        };
        for &a in ssa.block(blocks[0]).args() {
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
            for a in ssa.block(b).args() {
                if let Some(&x) = vid.get(a) {
                    touch(x, from);
                }
            }
            for o in ssa.block(b).ops() {
                let i = index[&o];
                for v in ssa.op_ref(o).operands() {
                    if let Some(&x) = vid.get(v) {
                        touch(x, 2 * i);
                    }
                }
                for &r in ssa.op_ref(o).results() {
                    match vid.get(&r) {
                        Some(&x) => touch(x, 2 * i + 1),
                        None => fix(r, 2 * i + 1),
                    }
                }
                if M::is_call(ssa, o) {
                    calls.push(2 * i + 1);
                }
            }
        }
        let mut intervals: Vec<Interval<M::Class>> = Vec::with_capacity(vals.len());
        for (x, &v) in vals.iter().enumerate() {
            let (class, _) = M::reg_of(ssa.value(v).ty()).expect("虚拟寄存器值");
            let (s, e) = (start[x], end[x].max(start[x]));
            let k = calls.partition_point(|&c| c <= s);
            let cross = calls.get(k).is_some_and(|&c| c < e);
            intervals.push(Interval { v, class, start: s, end: e, cross });
        }
        intervals.sort_by_key(|i| (i.start, i.end));

        // 分配
        let blocked = |class: M::Class, r: u8, s: u32, e: u32| fixed.iter().any(|&(c, n, fs, fe)| c == class && n == r && fs <= e && s <= fe);
        let mut locs: BTreeMap<ValueId, Loc> = BTreeMap::new();
        let mut saved: BTreeSet<(M::Class, u8)> = BTreeSet::new();
        // 活跃区间：（止, 值, 类, 寄存器）
        let mut active: Vec<(u32, ValueId, M::Class, u8)> = Vec::new();
        let mut spilled: Vec<ValueId> = Vec::new();
        for it in &intervals {
            // 没人用的结果写"丢弃"寄存器
            if ssa.value(it.v).defining_op().is_some()
                && !ssa.value(it.v).has_uses()
                && let Some(z) = M::sink(it.class)
            {
                locs.insert(it.v, Loc::Reg(z));
                continue;
            }
            active.retain(|a| a.0 >= it.start);
            let (caller, callee) = M::pool(it.class, with_fp);
            let order: Vec<u8> = if it.cross { callee.clone() } else { caller.iter().chain(&callee).copied().collect() };
            let is_free = |r: u8| order.contains(&r) && !active.iter().any(|a| a.2 == it.class && a.3 == r) && !blocked(it.class, r, it.start, it.end);
            // 拷贝两端尽量同一个寄存器：定义它的拷贝的源、拷贝它的目标
            let mut hints: Vec<u8> = Vec::new();
            if let Some(d) = ssa.value(it.v).defining_op()
                && let Some(src) = M::copy_src(ssa, d).or_else(|| M::tied(ssa, d).map(|i| ssa.op_ref(d).operands()[i]))
            {
                match (locs.get(&src).copied(), M::reg_of(ssa.value(src).ty())) {
                    (Some(Loc::Reg(r)), _) | (None, Some((_, Some(r)))) => hints.push(r),
                    _ => {}
                }
            }
            for u in ssa.value(it.v).uses() {
                if M::copy_src(ssa, u.op).is_some()
                    && let Some(&r) = ssa.op_ref(u.op).results().first()
                    && let Some((_, Some(n))) = M::reg_of(ssa.value(r).ty())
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
            if M::jump(self.ssa(), o).is_some() {
                continue;
            }
            // 操作数：同一个值只读一次；每类各用自己的临时寄存器
            let mut got: Vec<(ValueId, ValueId)> = Vec::new();
            let mut used: Vec<(M::Class, usize)> = Vec::new();
            let operands = self.ssa().op_ref(o).operands().to_vec();
            let mut c = Cursor { at: At::Before(o) };
            for (i, v) in operands.into_iter().enumerate() {
                let Some(&Loc::Slot(s)) = self.locs.get(&v) else { continue };
                let nv = match got.iter().find(|(old, _)| *old == v) {
                    Some(&(_, nv)) => nv,
                    None => {
                        let (class, _) = M::reg_of(self.ssa().value(v).ty()).expect("寄存器值");
                        let rd = next_scratch::<M>(&mut used, class).ok_or_else(|| format!("`{}` 溢出的操作数太多", self.ssa().op_ref(o).name()))?;
                        let ty = self.ssa().value(v).ty().clone().into_static();
                        let sp1 = self.sp1;
                        let nv = M::load(&mut self.cx, &mut c, &ty, sp1, s, Some(rd));
                        got.push((v, nv));
                        nv
                    }
                };
                self.cx.ssa.op_mut(o).set_operand(i, nv);
            }
            // 结果：换成临时寄存器，op 后存回
            let mut used: Vec<(M::Class, usize)> = Vec::new();
            let mut c = Cursor { at: At::After(o) };
            for r in self.ssa().op_ref(o).results().to_vec() {
                let Some(&Loc::Slot(s)) = self.locs.get(&r) else { continue };
                let (class, _) = M::reg_of(self.ssa().value(r).ty()).expect("寄存器值");
                let n = next_scratch::<M>(&mut used, class).ok_or("溢出的结果太多")?;
                let t = M::assign(self.ssa().value(r).ty(), n);
                self.cx.ssa.value_mut(r).set_ty(t);
                let sp1 = self.sp1;
                M::store(&mut self.cx, &mut c, r, sp1, s);
            }
        }
        Ok(())
    }

    /// 第 5 步中：读改写 op 的绑定 operand 与结果不在同一寄存器时，op 前把 operand 拷进结果的寄存器。
    /// 结果的寄存器在 op 处只可能被以这个 op 为最后使用者的 operand 占着，所以别的 operand 不能也在那里
    fn tie(&mut self) -> Result<(), String> {
        for o in self.ops() {
            let Some(i) = M::tied(self.ssa(), o) else { continue };
            let ssa = self.ssa();
            let v = ssa.op_ref(o).operands()[i];
            let num = |x: ValueId| M::reg_of(ssa.value(x).ty()).and_then(|(_, n)| n);
            let (Some(a), Some(r)) = (num(v), num(ssa.op_ref(o).result(0))) else {
                return Err(format!("`{}` 的绑定 operand 没分到寄存器", ssa.op_ref(o).name()));
            };
            if a == r {
                continue;
            }
            if ssa.op_ref(o).operands().iter().enumerate().any(|(k, &x)| k != i && num(x) == Some(r)) {
                return Err(format!("`{}` 的结果寄存器还被别的 operand 占着", ssa.op_ref(o).name()));
            }
            let mut c = Cursor { at: At::Before(o) };
            let nv = M::mv(&mut self.cx, &mut c, v, r);
            self.cx.ssa.op_mut(o).set_operand(i, nv);
        }
        Ok(())
    }

    /// 第 5 步后半：无条件跳转 / 落空前的并行拷贝；溢出的形参删掉
    fn pass_args(&mut self) -> Result<(), String> {
        let mut with_args: BTreeSet<BlockId> = BTreeSet::new();
        for b in self.ssa().region_ref(self.region).blocks().to_vec() {
            let Some(t) = self.ssa().block(b).ops().last() else { continue };
            let Some((dest, srcs)) = M::jump(self.ssa(), t) else { continue };
            if srcs.is_empty() {
                continue;
            }
            with_args.insert(dest);
            let kept = self.parallel_copy(t, dest, &srcs)?;
            M::set_jump_args(self.cx.ssa, t, kept)?;
        }
        for b in with_args {
            let args = self.ssa().block(b).args().to_vec();
            for (i, a) in args.into_iter().enumerate().rev() {
                if matches!(self.locs.get(&a), Some(Loc::Slot(_))) {
                    self.cx.ssa.block_mut(b).erase_arg(i);
                }
            }
        }
        Ok(())
    }

    /// 值 `v` 在哪：寄存器（类、编号）或栈槽
    fn place(&self, v: ValueId) -> Result<(M::Class, Loc), String> {
        let (class, num) = M::reg_of(self.ssa().value(v).ty()).ok_or("实参不是寄存器值")?;
        match (self.locs.get(&v), num) {
            (Some(&l), _) => Ok((class, l)),
            (None, Some(n)) => Ok((class, Loc::Reg(n))),
            (None, None) => Err("实参是没分配的虚拟寄存器值".into()),
        }
    }

    /// 在分支 `t` 前把实参 `srcs` 并行地放到 `dest` 的形参处；返回留在寄存器里的形参对应的新实参
    fn parallel_copy(&mut self, t: OpId, dest: BlockId, srcs: &[ValueId]) -> Result<Vec<ValueId>, String> {
        let args = self.ssa().block(dest).args().to_vec();
        if args.len() != srcs.len() {
            return Err("实参与形参个数不同".into());
        }
        let sp1 = self.sp1;
        let mut c = Cursor { at: At::Before(t) };
        let mut out: Vec<Option<ValueId>> = vec![None; args.len()];
        let mut moves: Vec<Move<M::Class>> = Vec::new();
        let mut loads: Vec<(usize, u8, i64)> = Vec::new();
        // 先存进溢出的形参（读的是还没被覆盖的寄存器）
        for (k, (&a, &s)) in args.iter().zip(srcs).enumerate() {
            let (class, dst) = self.place(a)?;
            let (_, src) = self.place(s)?;
            match (dst, src) {
                (Loc::Slot(d), Loc::Reg(_)) => M::store(&mut self.cx, &mut c, s, sp1, d),
                (Loc::Slot(d), Loc::Slot(o)) => {
                    let ty = self.ssa().value(s).ty().clone().into_static();
                    let v = M::load(&mut self.cx, &mut c, &ty, sp1, o, Some(M::scratch(class)[0]));
                    M::store(&mut self.cx, &mut c, v, sp1, d);
                }
                (Loc::Reg(d), Loc::Reg(m)) if d == m => out[k] = Some(s),
                (Loc::Reg(d), Loc::Reg(m)) => moves.push(Move { k, class, dst: d, src: s, src_reg: m }),
                (Loc::Reg(d), Loc::Slot(o)) => loads.push((k, d, o)),
            }
        }
        // 寄存器间：目标不再被别的移动读时先移；成环时借临时寄存器
        while !moves.is_empty() {
            let ready = moves.iter().position(|p| !moves.iter().any(|q| q.class == p.class && q.src_reg == p.dst));
            match ready {
                Some(i) => {
                    let p = moves.remove(i);
                    out[p.k] = Some(M::mv(&mut self.cx, &mut c, p.src, p.dst));
                }
                None => {
                    let (class, reg, src) = (moves[0].class, moves[0].src_reg, moves[0].src);
                    let scratch = M::scratch(class)[0];
                    let tmp = M::mv(&mut self.cx, &mut c, src, scratch);
                    for q in moves.iter_mut().filter(|q| q.class == class && q.src_reg == reg) {
                        q.src = tmp;
                        q.src_reg = scratch;
                    }
                }
            }
        }
        for (k, d, o) in loads {
            let ty = self.ssa().value(args[k]).ty().clone().into_static();
            out[k] = Some(M::load(&mut self.cx, &mut c, &ty, sp1, o, Some(d)));
        }
        Ok(args.iter().zip(out).filter(|(a, _)| matches!(self.locs.get(a), Some(Loc::Reg(_)))).filter_map(|(_, v)| v).collect())
    }
}

/// 类 `class` 的下一个临时寄存器（`used` 记各类已用的个数）
fn next_scratch<M: Machine>(used: &mut Vec<(M::Class, usize)>, class: M::Class) -> Option<u8> {
    let k = match used.iter_mut().find(|(c, _)| *c == class) {
        Some((_, k)) => k,
        None => {
            used.push((class, 0));
            &mut used.last_mut().expect("刚放进去").1
        }
    };
    let r = M::scratch(class).get(*k).copied();
    *k += 1;
    r
}
