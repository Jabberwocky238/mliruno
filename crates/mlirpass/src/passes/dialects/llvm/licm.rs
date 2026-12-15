//! `LoopHoist`：把循环里不变的纯运算提到循环前（LLVM `LICM` 的提升部分；mliruno 专有，`llvm-licm`；上游的
//! `loop-invariant-code-motion` 只管带 region 的循环 op）。不限方言：llvm 方言上跑，选指令之后在机器方言上也跑一次
//! （同 LLVM 的 `MachineLICM`）。
//!
//! - 循环见 `loops.rs`；从循环外进头的唯一前驱只跳头（终结符只有这一个后继）时就是前置块；llvm 方言的循环缺前置块时
//!   在它和头之间插一个（参数同头，原样转交），机器方言的不插、不提。
//! - 能提的：操作数都在循环外定义（或已提出去）、单个结果、没有 region、声明了不碰内存（访存事实为空，如
//!   `NoMemoryEffect`）、不会出错的 op；会出错的只有 llvm 的整数除法 / 取余，只在除数是非零常量（`sdiv` / `srem`
//!   还不能是 -1）时提（机器的除法不陷入）。提出去的 op 多算一次也没有副作用（结果至多是 poison，不用就无妨），
//!   所以不要求循环一定执行。
//! - 读内存（`llvm.load` 等声明了访存事实的读）由别名分析（`crate::alias`）判断：不是 volatile / 原子、地址循环不变、
//!   循环里没有可能改到它的写（访存不明的 op 只改不到没逃逸的 `alloca`），且提前读不会出错（地址一定能访问：
//!   带 `llvm.dereferenceable` 的参数、常量大小的 `alloca` 里的常量偏移；或者读每次进循环都一定执行、循环里没有
//!   访存不明的 op——原本就要读，提前读出错也是原本就会出错）。
//! - 里层循环先提（提到里层前置块，它在外层循环里，外层再接着提）。

use core::marker::PhantomData;
use alloc::vec::Vec;

use mlircontext::{Context, OpId, RegionId, Traits, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::{Access, AccessKind, AccessResource, At, Dialects, Exec, SsaCfg};

use super::super::super::conversions::Build;
use super::instcombine::{cint, mask, width};
use super::loops::{block_in, edge_operands, loops, Cfg, Loop};
use crate::alias::{AliasResult, FuncAlias, PtrWidth, P64};
use crate::passes::manager::{isolated_children, run_each};
use crate::{BranchTable, Pass, PassCx, PassError};

/// 循环不变量外提
/// 指针宽度是类型参数（[`P64`] / [`P32`]）
pub struct LoopHoist<P = P64> {
    width: PhantomData<fn() -> P>,
    /// 试验开关 MLIRUNO_EXP_PROMOTE / MLIRUNO_EXP_SINK，建 pass 时读一次
    promote: bool,
    sink: bool,
    /// 试验开关 MLIRUNO_EXP_SINK2（见 [`sink`] 的 `wide`），建 pass 时读一次
    sink2: bool,
    /// 试验开关 MLIRUNO_EXP_SINKFIRST（见 [`sink`] 的 `first`），建 pass 时读一次
    sinkfirst: bool,
}

impl<P> Default for LoopHoist<P> {
    fn default() -> Self {
        Self { width: PhantomData, promote: std::env::var_os("MLIRUNO_EXP_PROMOTE").is_some(), sink: std::env::var_os("MLIRUNO_EXP_SINK").is_some(), sink2: std::env::var_os("MLIRUNO_EXP_SINK2").is_some(), sinkfirst: std::env::var_os("MLIRUNO_EXP_SINKFIRST").is_some() }
    }
}

impl<P> LoopHoist<P> {
    pub fn new() -> Self {
        Self::default()
    }
}

impl<P: PtrWidth> Pass for LoopHoist<P> {
    fn name(&self) -> &str {
        "llvm-licm"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            let children = isolated_children(ctx, ssa, op);
            return run_each(self, cx, ssa, children, exec);
        }
        for r in ssa.op(op).regions().to_vec() {
            // 先给缺前置块的循环插前置块：一轮插完所有循环（各自只改进自己头的入边，互不影响），改了结构就重算再查一遍
            // （每轮只插一个时，dev 档循环多的大函数要重算 CFG / 支配树几百次）
            for _ in 0..256 {
                let Some(cfg) = Cfg::new(ssa, r) else { break };
                if !loops(&cfg).iter().fold(false, |changed, l| ensure_preheader(cx, ssa, &cfg, l) | changed) {
                    break;
                }
            }
            let Some(cfg) = Cfg::new(ssa, r) else { continue };
            let fa = FuncAlias::<P>::new(ssa, op, r);
            let mem = Mem { ctx, fa: &fa, dialects: cx.dialects() };
            for l in loops(&cfg) {
                hoist(ssa, r, &cfg, &l, &mem);
            }
            if self.promote {
                let branches = BranchTable::upstream();
                for l in loops(&cfg) {
                    promote(ssa, &cfg, &l, &mem, &branches);
                }
            }
            // 试验中（开关 MLIRUNO_EXP_SINK）：只在循环外用到的纯运算沉到出口（同 LLVM LICM 的 sink）
            if self.sink || self.sink2 {
                for _ in 0..8 {
                    let Some(cfg) = Cfg::new(ssa, r) else { break };
                    if !loops(&cfg).iter().fold(false, |ch, l| sink(ssa, r, &cfg, l, &mem, self.sink2, self.sinkfirst) | ch) {
                        break;
                    }
                }
            }
        }
        Ok(())
    }
}

/// 循环的前置块：从循环外进头的唯一前驱，且只跳头（终结符只有这一个后继）
fn preheader(ssa: &SsaCfg<'_>, cfg: &Cfg, l: &Loop) -> Option<usize> {
    let p = l.entering(cfg)?;
    let t = ssa.block(cfg.blocks[p]).last_op()?;
    (ssa.op(t).successors() == [cfg.blocks[l.header]]).then_some(p)
}

/// 缺前置块（唯一外前驱还跳别处）时插一个；插了返回真
pub(super) fn ensure_preheader(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, cfg: &Cfg, l: &Loop) -> bool {
    if preheader(ssa, cfg, l).is_some() {
        return false;
    }
    // 只给 llvm 方言插（新块的跳转是 `llvm.br`）
    if !ssa.block(cfg.blocks[l.header]).ops().all(|o| ssa.op(o).data().dialect() == "llvm") {
        return false;
    }
    let Some(p) = l.entering(cfg) else { return false };
    let (pb, hb) = (cfg.blocks[p], cfg.blocks[l.header]);
    let Some(t) = ssa.block(pb).last_op() else { return false };
    let slots: Vec<usize> = ssa.op(t).successors().iter().enumerate().filter(|&(_, &s)| s == hb).map(|(i, _)| i).collect();
    if slots.len() != 1 {
        return false;
    }
    let Some(r) = ssa.block(hb).parent() else { return false };
    let at = ssa.region(r).blocks().iter().position(|&b| b == hb).unwrap_or(0);
    let nb = ssa.region_mut(r).insert_block(at);
    let tys: Vec<_> = ssa.block(hb).args().iter().map(|&a| ssa.value(a).ty().clone()).collect();
    let args: Vec<_> = tys.into_iter().map(|ty| ssa.block_mut(nb).add_arg(ty, None)).collect();
    Build::new(ssa, cx.dialects()).op(&llvm::BrOp { dest: hb, dest_operands: args, ..Default::default() }, At::End(nb));
    ssa.op_mut(t).set_successor(slots[0], nb);
    true
}

/// `v` 的使用者都把它送进 fp / SIMD 寄存器（结果在 fp / SIMD 寄存器里），或者是结果仍在通用寄存器、再往下 `depth`
/// 步之内都这样的中间步（`movk` 链等）
fn feeds_vector(ssa: &SsaCfg<'_>, v: ValueId, depth: u32) -> bool {
    use mlirformat::dialects::aarch64::Fpr;
    let uses = ssa.value(v).uses();
    !uses.is_empty()
        && uses.iter().all(|u| {
            let op = ssa.op(u.op);
            let &[r] = op.results() else { return false };
            Fpr::try_from(ssa.value(r).ty()).is_ok() || (depth > 0 && op.data().dialect() != "llvm" && feeds_vector(ssa, r, depth - 1))
        })
}

/// `o` 能提：单个结果、没有 region、声明了不碰内存、不会出错
fn hoistable<P: PtrWidth>(ssa: &SsaCfg<'_>, mem: &Mem<'_, P>, o: OpId) -> bool {
    let op = ssa.op(o);
    if !op.regions().is_empty() || op.results().len() != 1 {
        return false;
    }
    // 结果在定死的寄存器里（条件标志、物理寄存器）的不挪：循环里别的 op 会改写它
    if op.results().iter().any(|&r| crate::passes::transforms::fixed_register(ssa.value(r).ty())) {
        return false;
    }
    let pure = mem.dialects.mem_access(mem.ctx, ssa, o).is_some_and(|a| a.is_empty());
    if !pure {
        return false;
    }
    // 机器方言的常量物化（没有 operand 的 `movz` / `adrp` 等）不提：它们是有意放在用处旁边的（`llvm-remat-constants`、
    // 寄存器分配的重算），提出去只会占着寄存器跨过整个循环。例外：只喂向量常量的（经 `movk` 等通用寄存器上的中间步，
    // 最终都给结果在 fp / SIMD 寄存器里的 op，如 `fmov d, x` / `dup v, w`）——向量常量拼起来要好几条，每圈重做划不来，
    // fp 寄存器也多（op_sum_u8 的 tbl 下标表，同 LLVM 把它们提到循环外）
    if op.operands().is_empty() && op.data().dialect() != "llvm" && !feeds_vector(ssa, op.result(0), 4) {
        return false;
    }
    // 会陷入的只有 llvm 的整数除法 / 取余
    let traps = op.is::<llvm::UDivOp>() || op.is::<llvm::URemOp>() || op.is::<llvm::SDivOp>() || op.is::<llvm::SRemOp>();
    if !traps {
        return true;
    }

    // 除法 / 取余：除数是非零常量（有符号的还不能是 -1）
    let divisor = |rhs, signed: bool| {
        let Some(w) = width(ssa.value(rhs).ty()) else { return false };
        cint(ssa, rhs).is_some_and(|c| c != 0 && !(signed && c == mask(u64::MAX, w)))
    };
    if let Some(d) = op.get::<llvm::UDivOp>() {
        divisor(d.rhs, false)
    } else if let Some(d) = op.get::<llvm::URemOp>() {
        divisor(d.rhs, false)
    } else if let Some(d) = op.get::<llvm::SDivOp>() {
        divisor(d.rhs, true)
    } else if let Some(d) = op.get::<llvm::SRemOp>() {
        divisor(d.rhs, true)
    } else {
        false
    }
}

/// 判断读能不能提要用的
struct Mem<'m, P> {
    ctx: &'m Context,
    fa: &'m FuncAlias<P>,
    dialects: &'m Dialects,
}

/// 循环里的写
struct Writes {
    /// 声明了访存事实的写
    known: Vec<Access>,
    /// 有访存不明的 op
    unknown: bool,
    /// 有 volatile / 原子的访存
    ordered: bool,
}

impl<P: PtrWidth> Mem<'_, P> {
    fn writes(&self, ssa: &SsaCfg<'_>, cfg: &Cfg, l: &Loop) -> Writes {
        let mut w = Writes { known: Vec::new(), unknown: false, ordered: false };
        for &b in &l.body {
            for o in ssa.block(cfg.blocks[b]).ops() {
                for x in ssa.op(o).preorder() {
                    // 机器方言的普通跳转（条件 / 无条件 / 落空）只声明了终结符、没声明访存，但不读写内存；不算访存不明
                    // （尾调用等会调函数的终结符照旧算）
                    if plain_branch(self.ctx, ssa, x) {
                        continue;
                    }
                    match self.dialects.mem_access(self.ctx, ssa, x) {
                        Some(acc) => {
                            w.ordered |= acc.iter().any(|a| a.ordered);
                            // 易变状态的读写不碰内存；释放算写
                            w.known.extend(acc.into_iter().filter(|a| matches!(a.kind, AccessKind::Write | AccessKind::Free) && a.resource == AccessResource::Memory));
                        }
                        None => w.unknown = true,
                    }
                }
            }
        }
        w
    }

    /// 读 `o` 提到循环外后读到的值不变、提前读不会出错。`always`：`o` 每次进循环都一定执行（见 [`always_runs`]），
    /// 地址证不出一定能访问也能提——原本就要读，只是提前到前置块
    fn load_hoistable(&self, ssa: &SsaCfg<'_>, o: OpId, w: &Writes, always: bool) -> bool {
        if w.ordered {
            return false;
        }
        let Some(acc) = self.dialects.mem_access(self.ctx, ssa, o) else { return false };
        let [a] = acc.as_slice() else { return false };
        if a.kind != AccessKind::Read || a.ordered || ssa.op(o).results().len() != 1 {
            return false;
        }
        let loc = self.fa.loc(ssa, a);
        if !(self.fa.dereferenceable(&loc) || always && !w.unknown) || (w.unknown && self.fa.unknown_clobbers(&loc)) {
            return false;
        }
        w.known.iter().all(|x| self.fa.alias(ssa, x, a) == AliasResult::No)
    }
}

/// 机器方言里不调用、不读写内存的跳转类终结符（`b` / `b.cond` / `cbz` / `cbnz` / `tbz` / `tbnz` / `fallthrough`，riscv
/// 的条件跳转 / `j` 同理）：终结符、没有 region、名字不是调用 / 返回 / 跳转表一类
fn plain_branch(ctx: &Context, ssa: &SsaCfg<'_>, o: OpId) -> bool {
    let op = ssa.op(o);
    let name = op.name();
    op.data().dialect() != "llvm"
        && ctx.has_trait(op.data(), Traits::IS_TERMINATOR)
        && op.regions().is_empty()
        && !["tail", "ret", "invoke", "call", "table", "svc", "brk", "ecall", "ebreak", "trap", "unreachable"].iter().any(|k| name.contains(k))
}

fn is_cmp(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    let op = ssa.op(o);
    op.is::<llvm::ICmpOp>() || op.is::<llvm::FCmpOp>()
}

/// 比较留在循环里：有用处留在循环里（条件分支、操作数随循环变的 select 等）。提出去只会把 0 / 1 物化在前置块、
/// 整个循环占一个寄存器（多半溢出），用处还得重新比较一次（同 LLVM CodeGenPrepare 把比较沉回分支旁边）；
/// 用处自己也是能提的循环不变量（其余操作数都在循环外）时照常提
fn cmp_stays<P: PtrWidth>(ssa: &SsaCfg<'_>, mem: &Mem<'_, P>, r: RegionId, cfg: &Cfg, l: &Loop, o: OpId) -> bool {
    let outside = |v: ValueId| {
        let def = match ssa.value(v).defining_op() {
            Some(d) => block_in(ssa, d, r),
            None => match ssa.value(v).def() {
                mlirformat::Def::Arg(b, _) => Some(b),
                _ => None,
            },
        };
        def.and_then(|d| cfg.index(d)).is_some_and(|d| !l.contains(d))
    };
    let res = ssa.op(o).result(0);
    ssa.value(res).uses().iter().map(|u| u.op).any(|u| {
        let in_loop = block_in(ssa, u, r).and_then(|b| cfg.index(b)).is_some_and(|b| l.contains(b));
        in_loop && !(hoistable(ssa, mem, u) && ssa.op(u).operands().iter().all(|&v| v == res || outside(v)))
    })
}

/// 块 `b` 每次进循环都一定执行（同 LLVM `isGuaranteedToExecute`）：它支配循环里每个离开循环的块（有后继在循环外，
/// 或没有后继——`unreachable` / 返回）。转成先判断一次、回边上判断（LoopRotate）的循环，判断所在的块就是这样；
/// 头里判断的循环，循环体不是（零圈时不执行）。循环里没有访存不明的 op（调用可能不返回）由调用方另查
fn always_runs(cfg: &Cfg, l: &Loop, b: usize) -> bool {
    l.body.iter().all(|&x| {
        let leaves = cfg.succs[x].is_empty() || cfg.succs[x].iter().any(|&s| !l.contains(s));
        !leaves || cfg.dominates(b, x)
    })
}

/// 把循环 `l` 里的纯运算沉到它所在块 b 的一个后继 S（S 只有 b 一个前驱、支配它的所有用处；同 LLVM InstCombine 的
/// tryToSinkInstruction，出口块是特例）。serde_json 转义扫描的循环里，找到要转义的字节之后才用的地址、剩余长度每个字节都算
/// 一次。只做 llvm 方言（机器方言的寄存器约束另说）；沉了返回真
/// `wide`（试验中：开关 MLIRUNO_EXP_SINK2）：不在回边分岔上的块也沉，但要求运算的每个操作数过了 b 还活着
/// （b 支配的别的块里另有用处：分岔处同时活着的值不增加；不限条件时 regex 解析函数活跃区间变了、静态 +360）——hex 编码循环里只在写多字节
/// 字符的慢路径才用的 `ptr + len`
/// `first`（试验中：开关 MLIRUNO_EXP_SINKFIRST）：沉到的块里就有它的用处时放在第一个用处前（不是块首）：json BTreeMap::insert 的
/// memcmp 搜索环，"下一个游标" p + 24、"下一个下标" k + 1 一路沉到回边块，放在块首仍在 memcmp 调用前、跨着调用活着
fn sink<P: PtrWidth>(ssa: &mut SsaCfg<'_>, r: RegionId, cfg: &Cfg, l: &Loop, mem: &Mem<'_, P>, wide: bool, first: bool) -> bool {
    let machine = ssa.block(cfg.blocks[l.header]).ops().any(|o| ssa.op(o).data().dialect() != "llvm");
    if machine {
        return false;
    }
    let mut moved = false;
    for &b in &l.body {
        let ops: Vec<OpId> = ssa.block(cfg.blocks[b]).ops().collect();
        for &o in ops.iter().rev() {
            if !hoistable(ssa, mem, o) || ssa.op(o).results().len() != 1 {
                continue;
            }
            let res = ssa.op(o).result(0);
            // 只沉标量（整数 / 指针 / 浮点）结果的运算，常量类不动：结构体 / 向量值后面还要拆开（foldhash 的
            // struct<(i8, i1)> 沉下去以后成了块参数，选指令放不进寄存器）
            let ty = ssa.value(res).ty();
            let scalar = width(ty).is_some() || crate::alias::is_llvm_ptr(ty) || matches!(ty.to_string().as_str(), "f32" | "f64" | "f16");
            let konst = ssa.op(o).operands().is_empty();
            // 操作数也都是标量：extractvalue 从 cmpxchg 的 {i8, i1} 里取值沉下去以后，之后的化简把它改成跨块传整个结构体
            let scalar_in = ssa.op(o).operands().iter().all(|&v| {
                let t = ssa.value(v).ty();
                width(t).is_some() || crate::alias::is_llvm_ptr(t) || matches!(t.to_string().as_str(), "f32" | "f64" | "f16")
            });
            if !scalar || konst || !scalar_in {
                continue;
            }
            let uses: Vec<usize> = match ssa.value(res).uses().iter().map(|u| block_in(ssa, u.op, r).and_then(|x| cfg.index(x))).collect::<Option<Vec<usize>>>() {
                Some(v) if !v.is_empty() => v,
                _ => continue,
            };
            if uses.iter().any(|&u| u == b) {
                // `first`：用处全在本块、与第一个用处之间隔着调用时挪到第一个用处前（不跨着调用活着）。json insert 搜索环的
                // "下一个下标" k + 1 在回边块开头算、回边的 switch 在 memcmp 之后才用
                if first && uses.iter().all(|&u| u == b) {
                    let users: Vec<OpId> = ssa.value(res).uses().iter().map(|u| u.op).collect();
                    let bb = cfg.blocks[b];
                    if let Some(f) = ssa.block(bb).ops().find(|x| users.contains(x)) {
                        let mut x = ssa.op(o).next();
                        let mut call = false;
                        while let Some(y) = x {
                            if y == f {
                                break;
                            }
                            call |= ssa.op(y).is::<llvm::CallOp>();
                            x = ssa.op(y).next();
                        }
                        if call && ssa.op(o).is_before(f) {
                            ssa.op_mut(o).move_to(At::Before(f));
                            moved = true;
                        }
                    }
                }
                continue;
            }
            // 沉到 b 的一个后继 S：S 只有 b 一个前驱、支配所有用处（同 LLVM InstCombine tryToSinkInstruction；S 只有一个前驱，
            // 不会是循环头）。转义扫描的循环里处理转义的路径也在循环体内，用处在那条路径上
            // 只在 b 是回边块（一边直接回循环头）时、沉到另一边：离开最紧那一圈的方向（逐字节扫描 vs 找到要转义的字节）；
            // 循环里不在回边分岔上的块、循环外的直线代码都不动（不然 regex 解析函数挪动后活跃区间变了，静态 +360）
            let latch_fork = cfg.succs[b].contains(&l.header);
            if !latch_fork && !wide {
                continue;
            }
            let Some(e) = cfg.succs[b].iter().copied().find(|&e| e != l.header && cfg.preds[e][..] == [b] && uses.iter().all(|&u| cfg.dominates(e, u))) else {
                // 地址计算（gep）的用处分在 b 的几个后继里（试验中：同在开关 MLIRUNO_EXP_SINK2 下）：每个后继各复制一份
                // （同 LLVM CodeGenPrepare 把寻址下沉到用处所在的块）——快路径那份被选指令并进访存的寻址，慢路径那份单独算；
                // hex 编码循环里 `ptr + len` 快路径 strb [x1, x19] 用、慢路径写多字节字符也用，原来每圈都单独算一次 add
                if wide && ssa.op(o).is::<llvm::GEPOp>() && split_into_succs(ssa, r, cfg, l, b, o, &uses) {
                    moved = true;
                }
                continue;
            };
            if !latch_fork {
                // 每个操作数过了 b 还活着（b 支配的别的块里另有用处；常量、在循环外定义的不算）：分岔处同时活着的值不增加
                let lives = ssa.op(o).operands().iter().all(|&v| {
                    let outside = ssa.value(v).defining_op().and_then(|d| block_in(ssa, d, r)).and_then(|x| cfg.index(x)).is_none_or(|x| !l.body.contains(&x));
                    let konst = ssa.value(v).defining_op().is_some_and(|d| ssa.op(d).operands().is_empty() && ssa.op(d).regions().is_empty());
                    outside
                        || konst
                        || ssa.value(v).uses().iter().any(|u| u.op != o && block_in(ssa, u.op, r).and_then(|x| cfg.index(x)).is_some_and(|x| x != b && cfg.dominates(b, x)))
                });
                if !lives {
                    continue;
                }
            }
            let eb = cfg.blocks[e];
            let users: Vec<OpId> = ssa.value(res).uses().iter().map(|u| u.op).collect();
            let at_use = if first { ssa.block(eb).ops().find(|x| users.contains(x)) } else { None };
            let at = at_use.or_else(|| ssa.block(eb).first_op()).map_or(At::End(eb), At::Before);
            ssa.op_mut(o).move_to(at);
            moved = true;
        }
    }
    moved
}

/// 把块 `b` 里的 `o`（结果只在 b 之外用，`uses` 是用处所在的块）复制到 b 的各个后继：每个用处都要被某个只有 b 一个前驱、
/// 不是循环头的后继支配；每个这样的后继开头放一份，它支配的用处改用这份，原 op 删掉。做了返回真
fn split_into_succs(ssa: &mut SsaCfg<'_>, r: RegionId, cfg: &Cfg, l: &Loop, b: usize, o: OpId, uses: &[usize]) -> bool {
    let succs: Vec<usize> = cfg.succs[b].iter().copied().filter(|&e| e != l.header && cfg.preds[e][..] == [b]).collect();
    if succs.len() < 2 || !uses.iter().all(|&u| succs.iter().any(|&e| cfg.dominates(e, u))) {
        return false;
    }
    let res = ssa.op(o).result(0);
    // 用处里有分支传参（指针加一经各个 case 的回边传回循环头：switch_dense 的 16 路）时不复制：复制只省得了被寻址吸收的那份，
    // 传参的每份都要单独算，还丢了原来的后变址读
    if ssa.value(res).uses().iter().any(|u| !ssa.op(u.op).successors().is_empty()) {
        return false;
    }
    for &e in &succs {
        let mine: Vec<mlirformat::Use> = ssa.value(res).uses().iter().filter(|u| block_in(ssa, u.op, r).and_then(|x| cfg.index(x)).is_some_and(|x| cfg.dominates(e, x))).cloned().collect();
        if mine.is_empty() {
            continue;
        }
        let eb = cfg.blocks[e];
        let at = ssa.block(eb).first_op().map_or(At::End(eb), At::Before);
        let c = ssa.op_mut(o).clone_op(&mut mlirformat::Mapping::new());
        ssa.op_mut(c).insert(at);
        let cv = ssa.op(c).result(0);
        for u in mine {
            ssa.op_mut(u.op).set_operand(u.index as usize, cv);
        }
    }
    if ssa.value(res).has_uses() {
        return false;
    }
    ssa.op_mut(o).erase();
    true
}

/// 把循环 `l` 里能提的 op 提到前置块末尾（终结符前）；提了返回真
fn hoist<P: PtrWidth>(ssa: &mut SsaCfg<'_>, r: RegionId, cfg: &Cfg, l: &Loop, mem: &Mem<'_, P>) -> bool {
    let Some(p) = preheader(ssa, cfg, l) else { return false };
    let Some(term) = ssa.block(cfg.blocks[p]).last_op() else { return false };
    let writes = mem.writes(ssa, cfg, l);
    // 机器方言（选指令之后）：循环里有调用（或访存不明的 op）时不提（同 LLVM MachineLICM 在压力高时不提廉价指令）——
    // 提出去的值要跨过循环里的调用活着，只能占被调用者保存的寄存器，占满了寄存器分配就把循环携带的值溢出到栈上，
    // 每圈存取（regex epsilon_closure）
    let machine = ssa.block(cfg.blocks[l.header]).ops().any(|o| ssa.op(o).data().dialect() != "llvm");
    if machine && writes.unknown {
        return false;
    }
    let mut moved = false;
    // 按支配树先序走：定义先于使用，提出去的 op 的结果接着算作循环外
    for b in cfg.dom_order(&l.body) {
        let ops: Vec<OpId> = ssa.block(cfg.blocks[b]).ops().collect();
        for o in ops {
            if !hoistable(ssa, mem, o) && !mem.load_hoistable(ssa, o, &writes, always_runs(cfg, l, b)) {
                continue;
            }
            let invariant = ssa.op(o).operands().iter().all(|&v| {
                let def = match ssa.value(v).defining_op() {
                    Some(d) => block_in(ssa, d, r),
                    None => match ssa.value(v).def() {
                        mlirformat::Def::Arg(b, _) => Some(b),
                        _ => None,
                    },
                };
                def.and_then(|d| cfg.index(d)).is_some_and(|d| !l.contains(d))
            });
            if invariant && !(is_cmp(ssa, o) && cmp_stays(ssa, mem, r, cfg, l, o)) {
                ssa.op_mut(o).move_to(At::Before(term));
                moved = true;
            }
        }
    }
    moved
}

/// 一处地址在循环里的事件（按块内顺序）
enum Event {
    /// 读这个地址（要换成当前值的读）
    Use(OpId),
    /// 写这个地址（之后的当前值是写进去的值）
    Def(ValueId),
    /// 可能改到这个地址的别的 op（之后重读一次）
    Clobber(OpId),
}

/// 验证中（MLIRUNO_EXP_PROMOTE）：循环里同一地址（在循环外定义）的读换成 SSA 值，写照旧保留（同 LLVM GVN 跨回边的读转发 / LICM
/// 标量提升里"只换读"的那一半）：前置块里读一次作初值，循环里写进去的值就是之后的当前值，别名层判断可能改到它的 op 之后重读一次，
/// 合流块（含头）加块参数接各前驱末尾的当前值。前置块里那次读要么地址证得出可访问、要么头块里一进来就读它。只在循环里有写这个
/// 地址时做（没写的读 LICM 已经提了）。regex epsilon_closure 的 `stack.len` / `set.len`：每圈 pop / push 写回后下一圈又读
fn promote<P: PtrWidth>(ssa: &mut SsaCfg<'_>, cfg: &Cfg, l: &Loop, mem: &Mem<'_, P>, branches: &BranchTable) -> bool {
    let Some(p) = preheader(ssa, cfg, l) else { return false };
    let outside = |ssa: &SsaCfg<'_>, v: ValueId| ssa.value(v).block().and_then(|b| cfg.index(b)).is_none_or(|b| !l.contains(b));
    let mut addrs: Vec<ValueId> = Vec::new();
    for &b in &l.body {
        for o in ssa.block(cfg.blocks[b]).ops() {
            if let Some(ld) = ssa.op(o).get::<llvm::LoadOp>()
                && !ld.volatile_
                && ld.ordering.is_none()
                && outside(ssa, ld.addr)
                && !addrs.contains(&ld.addr)
            {
                addrs.push(ld.addr);
            }
        }
    }
    let mut changed = false;
    for a in addrs {
        changed |= promote_addr(ssa, cfg, l, mem, branches, p, a);
    }
    changed
}

/// [`promote`] 的一个地址
fn promote_addr<P: PtrWidth>(ssa: &mut SsaCfg<'_>, cfg: &Cfg, l: &Loop, mem: &Mem<'_, P>, branches: &BranchTable, p: usize, a: ValueId) -> bool {
    // 第一处读作模板（类型、对齐、访存事实）
    let tmpl = l.body.iter().flat_map(|&b| ssa.block(cfg.blocks[b]).ops()).find(|&o| ssa.op(o).get::<llvm::LoadOp>().is_some_and(|ld| ld.addr == a));
    let Some(tmpl) = tmpl else { return false };
    let Some(ld) = ssa.op(tmpl).get::<llvm::LoadOp>() else { return false };
    let ty = ld.res.clone();
    let Some(acc) = mem.dialects.mem_access(mem.ctx, ssa, tmpl) else { return false };
    let [acc_a] = acc.as_slice() else { return false };
    let loc = mem.fa.loc(ssa, acc_a);
    let mut events: Vec<Vec<Event>> = Vec::with_capacity(l.body.len());
    let mut defs = 0usize;
    for &b in &l.body {
        let mut ev = Vec::new();
        let bb = cfg.blocks[b];
        let last = ssa.block(bb).last_op();
        for o in ssa.block(bb).ops() {
            let op = ssa.op(o);
            // 同址：同一个地址值，或别名层判定一定是同一处（LICM 外提出好几份同样的 gep，CSE 之前地址值不同）
            let same = |ssa: &SsaCfg<'_>, addr: ValueId| {
                addr == a
                    || mem.dialects.mem_access(mem.ctx, ssa, o).is_some_and(|xs| matches!(xs.as_slice(), [x] if mem.fa.alias(ssa, x, acc_a) == AliasResult::Must))
            };
            if let Some(x) = op.get::<llvm::LoadOp>()
                && same(ssa, x.addr)
            {
                if x.volatile_ || x.ordering.is_some() || x.res != ty {
                    return false;
                }
                ev.push(Event::Use(o));
                continue;
            }
            if let Some(st) = op.get::<llvm::StoreOp>()
                && same(ssa, st.addr)
            {
                if st.volatile_ || st.ordering.is_some() || *ssa.value(st.value).ty() != ty {
                    return false;
                }
                defs += 1;
                ev.push(Event::Def(st.value));
                continue;
            }
            let clobber = if !op.regions().is_empty() {
                true
            } else if plain_branch(mem.ctx, ssa, o) {
                false
            } else {
                match mem.dialects.mem_access(mem.ctx, ssa, o) {
                    None => mem.fa.op_clobbers(ssa, o, &loc),
                    Some(xs) => {
                        if xs.iter().any(|x| x.ordered) {
                            return false;
                        }
                        xs.iter().any(|x| matches!(x.kind, AccessKind::Write | AccessKind::Free) && x.resource == AccessResource::Memory && mem.fa.alias(ssa, x, acc_a) != AliasResult::No)
                    }
                }
            };
            if clobber {
                // 终结符之后没法插重读
                if Some(o) == last {
                    return false;
                }
                ev.push(Event::Clobber(o));
            }
        }
        events.push(ev);
    }
    if defs == 0 {
        return false;
    }
    let pos = |b: usize| l.body.binary_search(&b).ok();
    // 前置块提前读：地址可访问，或头块第一件事就是读它
    let Some(hi) = pos(l.header) else { return false };
    if !mem.fa.dereferenceable(&loc) && !matches!(events[hi].first(), Some(Event::Use(_))) {
        return false;
    }
    // 入口处值是活的块（剪枝 SSA）：块里第一件事是读；或块里不写不改、循环里有个后继入口处活
    let n = l.body.len();
    let mut live_in = alloc::vec![false; n];
    let kills = |i: usize| events[i].iter().any(|e| !matches!(e, Event::Use(_)));
    loop {
        let mut grew = false;
        for i in 0..n {
            if live_in[i] {
                continue;
            }
            let b = l.body[i];
            let first_use = matches!(events[i].first(), Some(Event::Use(_)));
            let pass = !kills(i) && cfg.succs[b].iter().any(|&s| pos(s).is_some_and(|j| live_in[j]));
            if first_use || pass {
                live_in[i] = true;
                grew = true;
            }
        }
        if !grew {
            break;
        }
    }
    let live_out = |i: usize| cfg.succs[l.body[i]].iter().any(|&s| pos(s).is_some_and(|j| live_in[j]));
    // 要加块参数的块（头、循环里的合流块，且入口处值是活的）与它们的入边都要能加实参
    let joins: Vec<usize> = l.body.iter().copied().filter(|&b| (b == l.header || cfg.preds[b].len() > 1) && pos(b).is_some_and(|i| live_in[i])).collect();
    if joins.is_empty() {
        return false;
    }
    for &b in &joins {
        for &q in &cfg.preds[b] {
            if !(l.contains(q) || q == p) || edge_operands(ssa, branches, cfg.blocks[q], cfg.blocks[b]).is_none() {
                return false;
            }
        }
    }
    let Some(pterm) = ssa.block(cfg.blocks[p]).last_op() else { return false };
    let reload = |ssa: &mut SsaCfg<'_>, at: At| -> ValueId {
        let c = ssa.op_mut(tmpl).clone_op(&mut mlirformat::Mapping::new());
        ssa.op_mut(c).insert(at);
        ssa.op(c).result(0)
    };
    let init = reload(ssa, At::Before(pterm));
    // 改到它的 op 之后先不重读，后面真用到（读、或块末尾值还活）时才补
    enum Cur {
        Val(ValueId),
        After(OpId),
    }
    let get = |ssa: &mut SsaCfg<'_>, c: &mut Cur| -> ValueId {
        match *c {
            Cur::Val(v) => v,
            Cur::After(o) => {
                let v = reload(ssa, At::After(o));
                *c = Cur::Val(v);
                v
            }
        }
    };
    let mut vin: Vec<Option<ValueId>> = alloc::vec![None; l.body.len()];
    let mut vout: Vec<Option<ValueId>> = alloc::vec![None; l.body.len()];
    for &b in &joins {
        let i = pos(b).unwrap_or(0);
        vin[i] = Some(ssa.block_mut(cfg.blocks[b]).add_arg(ty.clone(), None));
    }
    // 循环里被换掉的读的结果 → 它的值（写进去的值可能就是这样一个读）
    let mut subst: Vec<(ValueId, ValueId)> = Vec::new();
    let resolve = |subst: &[(ValueId, ValueId)], v: ValueId| subst.iter().find(|(k, _)| *k == v).map_or(v, |&(_, x)| x);
    let mut uses: Vec<OpId> = Vec::new();
    for b in cfg.dom_order(&l.body) {
        let Some(i) = pos(b) else { continue };
        let cur = match vin[i] {
            Some(v) => v,
            None => {
                // 不是合流块：只有一个前驱（在循环里、支配它，按支配树先序已经算过）
                match cfg.preds[b].first().and_then(|&q| pos(q)).and_then(|j| vout[j]) {
                    Some(v) => v,
                    None => init,
                }
            }
        };
        vin[i] = Some(cur);
        let mut c = Cur::Val(cur);
        for e in core::mem::take(&mut events[i]) {
            match e {
                Event::Use(o) => {
                    let v = get(ssa, &mut c);
                    subst.push((ssa.op(o).result(0), v));
                    uses.push(o);
                }
                Event::Def(v) => c = Cur::Val(resolve(&subst, v)),
                Event::Clobber(o) => c = Cur::After(o),
            }
        }
        vout[i] = Some(if live_out(i) { get(ssa, &mut c) } else { match c { Cur::Val(v) => v, Cur::After(_) => init } });
    }
    for &b in &joins {
        for &q in &cfg.preds[b].clone() {
            let incoming = if q == p { init } else { pos(q).and_then(|j| vout[j]).unwrap_or(init) };
            let Some((term, slot, mut ins)) = edge_operands(ssa, branches, cfg.blocks[q], cfg.blocks[b]) else { continue };
            ins.push(incoming);
            if let Some(h) = branches.get(ssa.op(term).data().name()) {
                h.set_operands(ssa, term, slot, ins);
            }
        }
    }
    for o in uses {
        let res = ssa.op(o).result(0);
        let v = resolve(&subst, res);
        ssa.value_mut(res).replace_all_uses(v);
        ssa.op_mut(o).erase();
    }
    true
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(LoopHoist::<crate::alias::P64>::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 不变的乘法、按常量除提到前置块；依赖归纳变量的、按变量除的、读内存的留下
    #[test]
    fn hoist_invariants() {
        let src = r#"llvm.func @f(%a: i64, %b: i64, %p: !llvm.ptr) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c7 = llvm.mlir.constant(7 : i64) : i64
  llvm.br ^bb1(%c0, %c0 : i64, i64)
^bb1(%i: i64, %s: i64):
  %m = llvm.mul %a, %b : i64
  %d = llvm.udiv %m, %c7 : i64
  %q = llvm.udiv %a, %b : i64
  %v = llvm.load %p : !llvm.ptr -> i64
  %t = llvm.add %i, %d : i64
  %u = llvm.add %t, %q : i64
  %w = llvm.add %u, %v : i64
  %s2 = llvm.add %s, %w : i64
  %n = llvm.add %i, %c1 : i64
  %c = llvm.icmp "ult" %n, %a : i64
  llvm.cond_br %c, ^bb1(%n, %s2 : i64, i64), ^bb2
^bb2:
  llvm.return %s2 : i64
}
"#;
        let want = r#"llvm.func @f(%arg0: i64, %arg1: i64, %arg2: !llvm.ptr) -> i64 {
  %0 = llvm.mlir.constant(0 : i64) : i64
  %1 = llvm.mlir.constant(1 : i64) : i64
  %2 = llvm.mlir.constant(7 : i64) : i64
  %3 = llvm.mul %arg0, %arg1 : i64
  %4 = llvm.udiv %3, %2 : i64
  llvm.br ^bb1(%0, %0 : i64, i64)
^bb1(%5: i64, %6: i64):  // 2 preds: ^bb0, ^bb1
  %7 = llvm.udiv %arg0, %arg1 : i64
  %8 = llvm.load %arg2 : !llvm.ptr -> i64
  %9 = llvm.add %5, %4 : i64
  %10 = llvm.add %9, %7 : i64
  %11 = llvm.add %10, %8 : i64
  %12 = llvm.add %6, %11 : i64
  %13 = llvm.add %5, %1 : i64
  %14 = llvm.icmp "ult" %13, %arg0 : i64
  llvm.cond_br %14, ^bb1(%13, %12 : i64, i64), ^bb2
^bb2:  // pred: ^bb1
  llvm.return %12 : i64
}
"#;
        let got = run(src);
        assert_eq!(got, want, "{got}");
    }

    /// 读：noalias + dereferenceable 的参数上的读，循环里只有经别的指针的写、调用，提出去；参数没有 noalias 时不提
    /// 循环不变的比较：给循环里的条件分支用的留在原处（不物化成 0 / 1 占寄存器）；只给能提的 select 用的随它一起提
    #[test]
    fn invariant_cmp_stays_at_branch() {
        let src = r#"llvm.func @f(%a: i64, %b: i64, %n: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.br ^bb1(%c0, %c0 : i64, i64)
^bb1(%i: i64, %s: i64):
  %k = llvm.icmp "ult" %a, %b : i64
  llvm.cond_br %k, ^bb2, ^bb3(%s : i64)
^bb2:
  %e = llvm.icmp "eq" %a, %c0 : i64
  %m = llvm.select %e, %b, %a : i1, i64
  %s1 = llvm.add %s, %m : i64
  llvm.br ^bb3(%s1 : i64)
^bb3(%s2: i64):
  %i1 = llvm.add %i, %c1 : i64
  %c = llvm.icmp "ult" %i1, %n : i64
  llvm.cond_br %c, ^bb1(%i1, %s2 : i64, i64), ^bb4
^bb4:
  llvm.return %s2 : i64
}
"#;
        let got = run(src);
        let head = got.split("^bb1(").next().unwrap_or("");
        assert!(!head.contains("\"ult\" %arg0, %arg1"), "分支用的比较不该提：{got}");
        assert!(head.contains("icmp \"eq\"") && head.contains("llvm.select"), "select 及其比较应提：{got}");
    }

    /// 地址证不出一定能访问（普通参数）的读：每次进循环都一定执行（回边上判断的循环里，判断所在的块）时提；
    /// 头里判断的循环，读在循环体里（零圈时不执行），不提。循环里的写只写没逃逸的 alloca
    #[test]
    fn hoist_load_that_always_runs() {
        let rotated = r#"llvm.func @f(%p: !llvm.ptr, %n: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %a = llvm.alloca %c1 x i64 : (i64) -> !llvm.ptr
  llvm.br ^bb1(%c0, %c0 : i64, i64)
^bb1(%i: i64, %s: i64):
  %v = llvm.load %p : !llvm.ptr -> i64
  llvm.store %i, %a : i64, !llvm.ptr
  %s2 = llvm.add %s, %v : i64
  %i2 = llvm.add %i, %c1 : i64
  %c = llvm.icmp "ult" %i2, %n : i64
  llvm.cond_br %c, ^bb1(%i2, %s2 : i64, i64), ^bb2
^bb2:
  %w = llvm.load %a : !llvm.ptr -> i64
  %r = llvm.add %s2, %w : i64
  llvm.return %r : i64
}
"#;
        let got = run(rotated);
        assert!(!got.split("\n^bb1").nth(1).is_some_and(|b| b.split("\n^bb2").next().is_some_and(|l| l.contains("llvm.load %arg0"))), "{got}");
        let header_test = r#"llvm.func @f(%p: !llvm.ptr, %n: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %a = llvm.alloca %c1 x i64 : (i64) -> !llvm.ptr
  llvm.br ^bb1(%c0, %c0 : i64, i64)
^bb1(%i: i64, %s: i64):
  %c = llvm.icmp "ult" %i, %n : i64
  llvm.cond_br %c, ^bb2, ^bb3
^bb2:
  %v = llvm.load %p : !llvm.ptr -> i64
  llvm.store %i, %a : i64, !llvm.ptr
  %s2 = llvm.add %s, %v : i64
  %i2 = llvm.add %i, %c1 : i64
  llvm.br ^bb1(%i2, %s2 : i64, i64)
^bb3:
  %w = llvm.load %a : !llvm.ptr -> i64
  %r = llvm.add %s, %w : i64
  llvm.return %r : i64
}
"#;
        let got = run(header_test);
        assert!(got.split("\n^bb2").nth(1).is_some_and(|b| b.split("\n^bb3").next().is_some_and(|l| l.contains("llvm.load %arg0"))), "{got}");
    }

    #[test]
    fn hoist_noalias_load() {
        let f = |attr: &str| {
            alloc::format!(
                r#"llvm.func @g()
llvm.func @f(%p: !llvm.ptr{attr}, %q: !llvm.ptr, %n: i64) -> i64 {{
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.br ^bb1(%c0, %c0 : i64, i64)
^bb1(%i: i64, %s: i64):
  %f = llvm.getelementptr %p[8] : (!llvm.ptr) -> !llvm.ptr, i8
  %v = llvm.load %f : !llvm.ptr -> i64
  llvm.store %i, %q : i64, !llvm.ptr
  llvm.call @g() : () -> ()
  %s2 = llvm.add %s, %v : i64
  %i2 = llvm.add %i, %c1 : i64
  %c = llvm.icmp "ult" %i2, %n : i64
  llvm.cond_br %c, ^bb1(%i2, %s2 : i64, i64), ^bb2
^bb2:
  llvm.return %s2 : i64
}}
"#
            )
        };
        let in_loop = |got: &str| got.split("\n^bb1").nth(1).is_some_and(|body| body.contains("llvm.load"));
        let got = run(&f(" {llvm.noalias, llvm.dereferenceable = 16 : i64}"));
        assert!(!in_loop(&got), "{got}");
        let got = run(&f(" {llvm.dereferenceable = 16 : i64}"));
        assert!(in_loop(&got), "{got}");
    }
}
