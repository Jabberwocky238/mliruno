//! [`dead_code`]：随机的使用关系与逐轮整个扫的写法对照；长死链删干净
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, OpId};
use mlirformat::dialects::{builtin, llvm};
use mlircontext::{ControlFlowGraph, StaticSingleAssignment};
use mlirformat::Dialects;

use super::{Split, dead_code};
use crate::analysis::Shared;
use crate::{Behaviors, PassRewriter};

fn parse(ctx: &mut Context, src: &str) -> (Dialects, ControlFlowGraph) {
    let mut ds = Dialects::new();
    ds.add(builtin::BuiltinDialect::all());
    ds.add(llvm::LlvmDialect::all());
    ds.declare(ctx);
    let cfg = ds.parse((&crate::test_exec(), ctx), src).unwrap();
    (ds, cfg)
}

fn func(ssa: &StaticSingleAssignment<'_>) -> OpId {
    ssa.block(ssa.cfg().top()).last_op().unwrap()
}

fn removable(name: &str) -> bool {
    matches!(name, "llvm.add" | "llvm.mlir.constant")
}

/// 照定义写：反复整个扫，每遍删掉当时没人用的
fn sweep(ssa: &mut StaticSingleAssignment<'_>, f: OpId) -> usize {
    let mut rounds = 0;
    loop {
        let unused = |o: OpId| !ssa.op(o).results().is_empty() && ssa.op(o).results().iter().all(|&r| !ssa.value(r).has_uses());
        let dead: Vec<OpId> = Split::ops_within(ssa, f, &[]).into_iter().filter(|&o| removable(ssa.op(o).name()) && unused(o)).collect();
        if dead.is_empty() {
            return rounds;
        }
        rounds += 1;
        for o in dead.into_iter().rev() {
            ssa.op_mut(o).erase();
        }
    }
}

/// 留下的 op、它们的次序、各值使用者的次序都和逐轮整个扫的一样
#[test]
fn same_as_sweeping_until_nothing_changes() {
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as usize
    };
    let (mut deep, mut kept, mut cyclic) = (0, 0, 0);
    for case in 0..400 {
        let n = 1 + next(40);
        // 一半放在 module 顶层：那里可以先用后定义，使用关系随便成环
        let graph = case % 2 == 1;
        let head = if graph { "module {\n  %v0 = llvm.mlir.constant(0 : i32) : i32\n" } else { "llvm.func @g(i32) -> i32\nllvm.func @f(%v0: i32, %c: i1) {\n" };
        let mut src = String::from(head);
        for i in 1..=n {
            let last = if graph { n + 1 } else { i };
            let (a, b) = (next(last), next(last));
            src += &match next(12) {
                0 => alloc::format!("  %v{i} = llvm.mlir.constant({i} : i32) : i32\n"),
                1 if !graph => alloc::format!("  %v{i} = llvm.call @g(%v{a}) : (i32) -> i32\n"),
                2 => alloc::format!("  %v{i} = llvm.mul %v{a}, %v{b} : i32\n"),
                3 if !graph => alloc::format!("  %v{i} = llvm.add %v{a}, %v{a} : i32\n  llvm.cond_br %c, ^b{i}, ^b{i}\n^b{i}:\n"),
                _ => alloc::format!("  %v{i} = llvm.add %v{a}, %v{b} : i32\n"),
            };
        }
        src += if graph { "}\n" } else { "  llvm.return\n}\n" };
        let state = |ds: &Dialects, ctx: &Context, ssa: &StaticSingleAssignment<'_>| {
            let ops: Vec<OpId> = Split::ops_within(ssa, func(ssa), &[]);
            let uses: Vec<Vec<OpId>> = ops.iter().flat_map(|&o| ssa.op(o).results()).map(|&r| ssa.value(r).uses().iter().map(|u| u.op).collect()).collect();
            (ds.print((&crate::test_exec(), ctx), ssa, false), ops, uses)
        };
        let mut ctx = Context::new();
        let (ds, mut a_cfg) = parse(&mut ctx, &src);
        let mut a = StaticSingleAssignment::new(&mut a_cfg);
        let mut b_cfg = ds.parse((&crate::test_exec(), &ctx), &src).unwrap();
        let mut b = StaticSingleAssignment::new(&mut b_cfg);
        let (fa, fb) = (func(&a), func(&b));
        dead_code(&mut PassRewriter::new(&mut a, &ctx, &ds, Shared::new(&Behaviors::new(&ds))), fa, removable);
        let rounds = sweep(&mut b, fb);
        assert_eq!(state(&ds, &ctx, &a), state(&ds, &ctx, &b), "{src}");
        deep += usize::from(rounds >= 3);
        let left: Vec<OpId> = Split::ops_within(&a, fa, &[]);
        kept += usize::from(left.iter().any(|&o| removable(a.op(o).name())));
        // 留下的全是能删的，却一个也删不动：只能是互相引用成环
        cyclic += usize::from(!left.is_empty() && left.iter().all(|&o| removable(a.op(o).name())));
    }
    assert!(deep > 100 && kept > 100 && cyclic > 20, "死链三层以上的 {deep} 个，留下了能删的 op 的 {kept} 个，只剩环的 {cyclic} 个");
}

/// 两万条连成一串，末尾没人用：全删掉；中间有一条另有用处：它和它前面的都留着
#[test]
fn long_dead_chain() {
    let n = 20_000;
    for used in [None, Some(7)] {
        let mut src = String::from("llvm.func @g(i32)\nllvm.func @f(%v0: i32) {\n");
        for i in 1..=n {
            src += &alloc::format!("  %v{i} = llvm.add %v{}, %v0 : i32\n", i - 1);
            if used == Some(i) {
                src += &alloc::format!("  llvm.call @g(%v{i}) : (i32) -> ()\n");
            }
        }
        src += "  llvm.return\n}\n";
        let mut ctx = Context::new();
        let (ds, mut cfg) = parse(&mut ctx, &src);
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let f = func(&ssa);
        dead_code(&mut PassRewriter::new(&mut ssa, &ctx, &ds, Shared::new(&Behaviors::new(&ds))), f, removable);
        let left = Split::ops_within(&ssa, f, &[]).into_iter().filter(|&o| removable(ssa.op(o).name())).count();
        assert_eq!(left, used.unwrap_or(0));
    }
}
