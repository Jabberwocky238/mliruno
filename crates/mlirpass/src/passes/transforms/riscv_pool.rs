//! `RiscvConstPool`（`riscv-const-pool`）：模块级常量池，跑在分配前优化与分配之前（[`RiscvRegAlloc::const_pool`](super::RiscvRegAlloc::const_pool) 打开时由分配器自己先做），同 riscvc 给 docc 的 `pool` 选项：
//!
//! - 要两条及以上指令拼的常量（`lui` + `addi`、RV64 的移位拼法；选指令的 `li`）改成一条 `lw`（RV64 `ld`）从池里取；
//!   用得多的常量先进池。池是 `.rodata` 里的一个 `memref.global`，每个基址寄存器管它 4 KiB（偏移 −2048 … 2047）。
//! - 用到池的函数在入口把基址算进基址寄存器（`auipc` + `addi`，指向池 + 2048 + 4096·k）；模块里每个函数在调用模块外
//!   （或经指针）之后重算一遍，所以模块内基址寄存器总是本模块的池。基址寄存器整个模块归池用（`gp`、`tp` 本来就不分配），
//!   宿主要保证别的代码不依赖它们。

use mlirformat::Reg;
use core::marker::PhantomData;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{AttrData, OpId, Ty, ValueId};
use mlirformat::dialects::memref::GlobalOp;
use mlirformat::dialects::riscv::{self, Gpr, Hi20, Lo12, Symbol};
use mlircontext::{At, StaticSingleAssignment};
use mlirformat::{Cursor as TypeCursor, Dialects};

use super::regalloc::{Cursor, Cx, funcs};

use crate::passes::RvXlen;
use crate::{Pass, PassCx, PassError};
use crate::behaviors::riscv_const_of;

/// 池的符号名
const POOL: &str = "__uno_const_pool";
/// `auipc` 的结果寄存器（同寄存器分配的预处理，t3）
const AUIPC: u8 = 28;

/// 把要几条指令拼的常量放进模块级常量池；XLEN 是类型参数
pub struct RiscvConstPool<X> {
    xlen: PhantomData<fn() -> X>,
    bases: Vec<u8>,
}

impl<X> RiscvConstPool<X> {
    /// `bases`：基址寄存器（如 `gp`、`tp` 即 `[3, 4]`），整个模块里归池用
    pub fn new(bases: &[u8]) -> Self {
        Self { xlen: PhantomData, bases: bases.to_vec() }
    }
}

/// 池在模块里、基址寄存器整个模块共用：不按函数跑
impl<X: RvXlen, E: Executor + Sync> Pass<E> for RiscvConstPool<X> {
    fn name(&self) -> &str {
        "riscv-const-pool"
    }

    fn run(&self, (_, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        run::<X>(ssa, cx.dialects(), op, &self.bases).map_err(|e| PassError::new(Pass::<E>::name(self), e))
    }
}

/// 在 `op` 里的各 `func.func` 上做常量池（基址寄存器 `bases`）
pub(super) fn run<X: RvXlen>(ssa: &mut StaticSingleAssignment<'_>, dialects: &Dialects, op: OpId, bases: &[u8]) -> Result<(), String> {
    let ctx = &ssa.ctx().clone();
    let funcs = funcs(ssa, op);
    let Some(&first) = funcs.first() else { return Ok(()) };
    // 本模块定义的函数（调用它们不用重算基址）
    let defined: BTreeSet<String> = funcs.iter().filter_map(|&f| ssa.op(f).get::<mlirformat::dialects::func::FuncOp>().map(|x| x.sym_name)).collect();
    // 候选：拼常量的链的末端（还有不是拼常量的使用者），链长 ≥ 2
    let mut cands: Vec<(OpId, ValueId, i64)> = Vec::new();
    let mut count: BTreeMap<i64, usize> = BTreeMap::new();
    for &f in &funcs {
        for o in ops_of(ssa, f) {
            let [r] = ssa.op(o).results()[..] else { continue };
            if !is_virtual_gpr(ssa, r) || chain_len(ssa, r) < 2 {
                continue;
            }
            let Some(v) = riscv_const_of(ssa, r) else { continue };
            let tail = ssa.value(r).uses().iter().any(|u| ssa.op(u.op).results().first().is_none_or(|&x| riscv_const_of(ssa, x).is_none()));
            if tail {
                cands.push((o, r, v));
                *count.entry(v).or_default() += 1;
            }
        }
    }
    if cands.is_empty() {
        return Ok(());
    }
    // 同一块里不远处前面有另一个候选、两者之差放得进 12 位立即数时，不进池，改成
    // 「前者 + 差」（一条 addi，不读内存）；只算剩下的进池
    let near = near_bases(ssa, &cands);
    if near.iter().any(Option::is_some) {
        count.clear();
        for (k, &(_, _, v)) in cands.iter().enumerate() {
            if near[k].is_none() {
                *count.entry(v).or_default() += 1;
            }
        }
    }
    let w: usize = (X::BITS / 8) as usize;
    let per_base = 4096 / w;
    let mut ranked: Vec<(i64, usize)> = count.into_iter().collect();
    ranked.sort_by_key(|&(v, n)| (core::cmp::Reverse(n), v));
    ranked.truncate(bases.len() * per_base);
    let slot: BTreeMap<i64, usize> = ranked.iter().enumerate().map(|(i, &(v, _))| (v, i)).collect();

    let mut cx = Cx::new(ssa, dialects);
    // 各函数：入口算基址，常量改成从池里取
    let mut base_vals: BTreeMap<OpId, Vec<ValueId>> = BTreeMap::new();
    // 各候选改完之后放着它的值的 SSA 值（近值折叠的基）
    let mut held: Vec<ValueId> = cands.iter().map(|&(_, r, _)| r).collect();
    for (k, &(o, r, v)) in cands.iter().enumerate() {
        if let Some(j) = near[k] {
            let d = v - cands[j].2;
            let mut c = Cursor { at: At::Before(o) };
            let x = cx.val(&mut c, &riscv::Addi { rs1: held[j], imm: Lo12::Imm(d), ..Default::default() });
            cx.ssa.value_mut(r).replace_all_uses(x);
            erase_chain(cx.ssa, o);
            held[k] = x;
            continue;
        }
        let Some(&i) = slot.get(&v) else { continue };
        let f = func_of(cx.ssa, o).ok_or("常量不在函数里")?;
        if let std::collections::btree_map::Entry::Vacant(e) = base_vals.entry(f) {
            let entry = cx.ssa.region(cx.ssa.op(f).regions()[0]).blocks()[0];
            let mut c = Cursor { at: At::Start(entry) };
            let vals = bases.iter().enumerate().map(|(k, &b)| load_base(&mut cx, &mut c, k, b)).collect();
            e.insert(vals);
        }
        let base = base_vals[&f][i / per_base];
        let offset = Lo12::Imm((i % per_base * w) as i64 - 2048);
        let mut c = Cursor { at: At::Before(o) };
        let rd = Gpr::default();
        let x = cx.val(&mut c, &X::load_word(base, rd, offset));
        cx.ssa.value_mut(r).replace_all_uses(x);
        erase_chain(cx.ssa, o);
        held[k] = x;
    }
    // 调用模块外 / 经指针之后重算基址
    for &f in &funcs {
        for o in ops_of(cx.ssa, f) {
            let out = match cx.ssa.op(o).get::<riscv::Call>() {
                Some(call) => !defined.contains(&*call.target.name),
                None => cx.ssa.op(o).get::<riscv::Jalr>().is_some_and(|j| j.rd == Gpr::RA),
            };
            if out {
                let mut c = Cursor { at: At::After(o) };
                for (k, &b) in bases.iter().enumerate() {
                    load_base(&mut cx, &mut c, k, b);
                }
            }
        }
    }
    // 池
    let words: Vec<String> = ranked.iter().map(|&(v, _)| alloc::format!("{v}")).collect();
    let elem = alloc::format!("i{}", X::BITS);
    let mut c = Cursor { at: At::Before(first) };
    cx.put(
        &mut c,
        &GlobalOp {
            sym_name: String::from(POOL),
            sym_visibility: Some(String::from("private")),
            type_: TypeCursor::fixed_type(ctx, &alloc::format!("memref<{}x{elem}>", words.len())),
            initial_value: Some(ctx.attr(AttrData::Builtin { name: ctx.sym("dense"), body: ctx.sym(&alloc::format!("<[{}]>", words.join(", "))), ty: None })),
            constant: true,
            alignment: Some(ctx.attr(AttrData::int(w as i128, Some(Ty::I64)))),
            ..Default::default()
        },
    );
    Ok(())
}

/// 近值折叠最远隔几条 op（隔得越远，基的活跃范围越长、越占寄存器）
const NEAR_WINDOW: usize = 16;

/// 各候选的近值基：同一块里前面最近的、隔着不超过 [`NEAR_WINDOW`] 条 op、中间没有调用、值相差在 12 位立即数里的候选
fn near_bases(ssa: &StaticSingleAssignment<'_>, cands: &[(OpId, ValueId, i64)]) -> Vec<Option<usize>> {
    // 候选所在的块与块里的位置
    let mut pos: BTreeMap<OpId, (mlircontext::BlockId, usize)> = BTreeMap::new();
    let mut seen: BTreeSet<mlircontext::BlockId> = BTreeSet::new();
    for &(o, _, _) in cands {
        if let Some(b) = ssa.op(o).parent_block()
            && seen.insert(b)
        {
            for (i, x) in ssa.block(b).ops().enumerate() {
                pos.insert(x, (b, i));
            }
        }
    }
    let mut out = alloc::vec![None; cands.len()];
    for k in 1..cands.len() {
        let (o, _, v) = cands[k];
        let Some(&(b, i)) = pos.get(&o) else { continue };
        // 往前找：同块、窗口内的候选里第一个差值放得进立即数的；中间隔着调用就停
        for j in (0..k).rev() {
            let Some(&(jb, ji)) = pos.get(&cands[j].0) else { break };
            if jb != b || ji >= i || i - ji > NEAR_WINDOW {
                break;
            }
            if ssa.block(b).ops().skip(ji + 1).take(i - ji - 1).any(|x| matches!(ssa.op(x).name(), "riscv.call" | "riscv.jalr")) {
                break;
            }
            if v.checked_sub(cands[j].2).is_some_and(|d| (-2048..=2047).contains(&d)) {
                out[k] = Some(j);
                break;
            }
        }
    }
    out
}

/// 函数 `f` 里的 op（各块依次）
fn ops_of(ssa: &StaticSingleAssignment<'_>, f: OpId) -> Vec<OpId> {
    ssa.region(ssa.op(f).regions()[0]).blocks().iter().flat_map(|&b| ssa.block(b).ops()).collect()
}

/// op `o` 所在的函数
fn func_of(ssa: &StaticSingleAssignment<'_>, mut o: OpId) -> Option<OpId> {
    loop {
        o = ssa.block(ssa.op(o).parent_block()?).parent_op()?;
        if ssa.op(o).is::<mlirformat::dialects::func::FuncOp>() {
            return Some(o);
        }
    }
}

fn is_virtual_gpr(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> bool {
    let ctx = ssa.ctx();
    Gpr::from_type(ctx, ssa.value(v).ty()).is_ok_and(|g| g.num.is_none())
}

/// 拼出常量 `v` 的指令条数（从 `x0` / `lui` 起）
fn chain_len(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> usize {
    let Some(o) = ssa.value(v).defining_op() else { return 0 };
    let op = ssa.op(o);
    let src = if let Some(a) = op.get::<riscv::Addi>() {
        a.rs1
    } else if let Some(a) = op.get::<riscv::Addiw>() {
        a.rs1
    } else if let Some(a) = op.get::<riscv::Slli>() {
        a.rs1
    } else if let Some(a) = op.get::<riscv::SlliRv32>() {
        a.rs1
    } else {
        return usize::from(op.is::<riscv::Lui>());
    };
    1 + chain_len(ssa, src)
}

/// 删掉 `o` 及它拼常量用到的、已经没人用的前驱
fn erase_chain(ssa: &mut StaticSingleAssignment<'_>, o: OpId) {
    let mut stack = alloc::vec![o];
    while let Some(o) = stack.pop() {
        if ssa.op(o).results().iter().any(|&r| ssa.value(r).has_uses()) {
            continue;
        }
        let srcs: Vec<OpId> = ssa.op(o).operands().iter().filter_map(|&x| ssa.value(x).defining_op()).collect();
        ssa.op_mut(o).erase();
        stack.extend(srcs.into_iter().filter(|&s| !ssa.op(s).is::<riscv::Auipc>() && ssa.op(s).results().first().is_some_and(|&r| riscv_const_of(ssa, r).is_some())));
    }
}

/// 第 `k` 个基址寄存器 `b` = 池 + 2048 + 4096·k
fn load_base(cx: &mut Cx<'_, '_>, c: &mut Cursor, k: usize, b: u8) -> ValueId {
    let addend = 2048 + 4096 * k as i64;
    let hi = cx.val(c, &riscv::Auipc { rd: Gpr::x(AUIPC), imm: Hi20::Symbol(Symbol { name: POOL.into(), addend }), ..Default::default() });
    cx.val(c, &riscv::Addi { rs1: hi, rd: Gpr::x(b), imm: Lo12::PcrelLo, pair: Some(hi), ..Default::default() })
}
