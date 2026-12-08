//! 模块级常量池（[`RiscvRegAlloc::const_pool`](super::RiscvRegAlloc::const_pool) 打开时，寄存器分配之前做），同 riscvc 给 docc 的
//! `pool` 选项：
//!
//! - 要两条及以上指令拼的常量（`lui` + `addi`、RV64 的移位拼法；选指令的 `li`）改成一条 `lw`（RV64 `ld`）从池里取；
//!   用得多的常量先进池。池是 `.rodata` 里的一个 `memref.global`，每个基址寄存器管它 4 KiB（偏移 −2048 … 2047）。
//! - 用到池的函数在入口把基址算进基址寄存器（`auipc` + `addi`，指向池 + 2048 + 4096·k）；模块里每个函数在调用模块外
//!   （或经指针）之后重算一遍，所以模块内基址寄存器总是本模块的池。基址寄存器整个模块归池用（`gp`、`tp` 本来就不分配），
//!   宿主要保证别的代码不依赖它们。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, Type, ValueId};
use mlirformat::dialects::memref::GlobalOp;
use mlirformat::dialects::riscv::{self, Gpr, Hi20, Lo12, Symbol};
use mlirformat::{At, Cursor as TypeCursor, Dialects, SsaCfg};

use super::regalloc::{Cursor, Cx};
use super::riscv_regalloc::const_of;

/// 池的符号名
const POOL: &str = "__uno_const_pool";
/// `auipc` 的结果寄存器（同寄存器分配的预处理，t3）
const AUIPC: u8 = 28;

/// 在 `op` 里的各 `func.func` 上做常量池（基址寄存器 `bases`）
pub(super) fn run(ssa: &mut SsaCfg<'_>, dialects: &Dialects, op: OpId, bases: &[u8], rv32: bool) -> Result<(), String> {
    let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).name() == "func.func" && !ssa.region(ssa.op(o).region(0)).blocks().is_empty()).collect();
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
            let Some(v) = const_of(ssa, r) else { continue };
            let tail = ssa.value(r).uses().iter().any(|u| ssa.op(u.op).results().first().is_none_or(|&x| const_of(ssa, x).is_none()));
            if tail {
                cands.push((o, r, v));
                *count.entry(v).or_default() += 1;
            }
        }
    }
    if cands.is_empty() {
        return Ok(());
    }
    let w: usize = if rv32 { 4 } else { 8 };
    let per_base = 4096 / w;
    let mut ranked: Vec<(i64, usize)> = count.into_iter().collect();
    ranked.sort_by_key(|&(v, n)| (core::cmp::Reverse(n), v));
    ranked.truncate(bases.len() * per_base);
    let slot: BTreeMap<i64, usize> = ranked.iter().enumerate().map(|(i, &(v, _))| (v, i)).collect();

    let mut cx = Cx::new(ssa, dialects);
    // 各函数：入口算基址，常量改成从池里取
    let mut base_vals: BTreeMap<OpId, Vec<ValueId>> = BTreeMap::new();
    for &(o, r, v) in &cands {
        let Some(&i) = slot.get(&v) else { continue };
        let f = func_of(cx.ssa, o).ok_or("常量不在函数里")?;
        if !base_vals.contains_key(&f) {
            let entry = cx.ssa.region(cx.ssa.op(f).region(0)).blocks()[0];
            let mut c = Cursor { at: At::Start(entry) };
            let vals = bases.iter().enumerate().map(|(k, &b)| load_base(&mut cx, &mut c, k, b)).collect();
            base_vals.insert(f, vals);
        }
        let base = base_vals[&f][i / per_base];
        let offset = Lo12::Imm((i % per_base * w) as i64 - 2048);
        let mut c = Cursor { at: At::Before(o) };
        let rd = Gpr::default();
        let x = if rv32 { cx.val(&mut c, &riscv::Lw { rs1: base, rd, offset }) } else { cx.val(&mut c, &riscv::Ld { rs1: base, rd, offset }) };
        cx.ssa.value_mut(r).replace_all_uses(x);
        erase_chain(cx.ssa, o);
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
    let elem = if rv32 { "i32" } else { "i64" };
    let mut c = Cursor { at: At::Before(first) };
    cx.put(
        &mut c,
        &GlobalOp {
            sym_name: String::from(POOL),
            sym_visibility: Some(String::from("private")),
            type_: TypeCursor::fixed_type(&alloc::format!("memref<{}x{elem}>", words.len())),
            initial_value: Some(Attribute::Builtin { name: "dense".into(), body: alloc::format!("<[{}]>", words.join(", ")).into(), ty: None }),
            constant: true,
            alignment: Some(Attribute::Int { lit: alloc::format!("{w}").into(), ty: Some(Type::int(64)) }),
            ..Default::default()
        },
    );
    Ok(())
}

/// 函数 `f` 里的 op（各块依次）
fn ops_of(ssa: &SsaCfg<'_>, f: OpId) -> Vec<OpId> {
    ssa.region(ssa.op(f).region(0)).blocks().iter().flat_map(|&b| ssa.block(b).ops()).collect()
}

/// op `o` 所在的函数
fn func_of(ssa: &SsaCfg<'_>, mut o: OpId) -> Option<OpId> {
    loop {
        o = ssa.block(ssa.op(o).parent_block()?).parent_op()?;
        if ssa.op(o).name() == "func.func" {
            return Some(o);
        }
    }
}

fn is_virtual_gpr(ssa: &SsaCfg<'_>, v: ValueId) -> bool {
    Gpr::try_from(ssa.value(v).ty()).is_ok_and(|g| g.num.is_none())
}

/// 拼出常量 `v` 的指令条数（从 `x0` / `lui` 起）
fn chain_len(ssa: &SsaCfg<'_>, v: ValueId) -> usize {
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
fn erase_chain(ssa: &mut SsaCfg<'_>, o: OpId) {
    let mut stack = alloc::vec![o];
    while let Some(o) = stack.pop() {
        if ssa.op(o).results().iter().any(|&r| ssa.value(r).has_uses()) {
            continue;
        }
        let srcs: Vec<OpId> = ssa.op(o).operands().iter().filter_map(|&x| ssa.value(x).defining_op()).collect();
        ssa.op_mut(o).erase();
        stack.extend(srcs.into_iter().filter(|&s| ssa.op(s).name() != "riscv.auipc" && ssa.op(s).results().first().is_some_and(|&r| const_of(ssa, r).is_some())));
    }
}

/// 第 `k` 个基址寄存器 `b` = 池 + 2048 + 4096·k
fn load_base(cx: &mut Cx<'_, '_>, c: &mut Cursor, k: usize, b: u8) -> ValueId {
    let addend = 2048 + 4096 * k as i64;
    let hi = cx.val(c, &riscv::Auipc { rd: Gpr::x(AUIPC), imm: Hi20::Symbol(Symbol { name: POOL.into(), addend }) });
    cx.val(c, &riscv::Addi { rs1: hi, rd: Gpr::x(b), imm: Lo12::PcrelLo(hi) })
}
