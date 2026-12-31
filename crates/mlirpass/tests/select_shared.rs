//! 公共选指令层（`behaviors/select`）与各目标自己的规则怎么分工：小块复制就地展开的界线、`ctpop` 的展开。
//! 只选指令、不分配寄存器，数选出的 op。
#![cfg(all(feature = "dialect-aarch64", feature = "dialect-x86", feature = "dialect-riscv"))]

use std::num::NonZeroUsize;

use functable::MultiThreadExecutor;
use mlircontext::{Context, StaticSingleAssignment};
use mlirformat::dialects::{aarch64, riscv, x86};
use mlirformat::{Dialects, dialect};
use mlirpass::{Behaviors, LlvmToAarch64, LlvmToRiscv, LlvmToX86, PassManager};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Isa {
    Aarch64,
    X86,
    Riscv,
}

/// 选完指令的 op 名，依次
fn select(isa: Isa, ir: &str) -> Vec<String> {
    let exec = MultiThreadExecutor::from(NonZeroUsize::MIN);
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Llvm));
    let mut pm = PassManager::new();
    match isa {
        Isa::Aarch64 => {
            ds.add(aarch64::Aarch64::default());
            pm = pm.add(LlvmToAarch64::new());
        }
        Isa::X86 => {
            ds.add(x86::X86::<x86::Bits64>::default());
            pm = pm.add(LlvmToX86::new());
        }
        Isa::Riscv => {
            ds.add(riscv::Riscv::<riscv::Rv64>::default());
            pm = pm.add(LlvmToRiscv::new());
        }
    }
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let mut cfg = ds.parse((&exec, &ctx), ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    pm.run(&exec, &ds, &behaviors, &mut ssa).unwrap_or_else(|e| panic!("{isa:?}: {e}\n{ir}"));
    let tops: Vec<_> = ssa.block(ssa.cfg().top()).ops().collect();
    tops.iter().flat_map(|&t| ssa.op(t).preorder()).map(|o| ssa.op(o).name().to_string()).filter(|n| !n.starts_with("builtin.") && !n.contains(".func")).collect()
}

/// 名字以 `names` 之一开头（去掉方言前缀）的有几条
fn count(ops: &[String], names: &[&str]) -> usize {
    ops.iter().filter(|o| o.split_once('.').is_some_and(|(_, n)| names.iter().any(|p| n.starts_with(p)))).count()
}

/// 读、写、调用各几条
fn memory(isa: Isa, ops: &[String]) -> (usize, usize, usize) {
    match isa {
        Isa::Aarch64 => (count(ops, &["ldr", "ldp", "ldur"]), count(ops, &["str", "stp", "stur"]), count(ops, &["bl"])),
        Isa::X86 => (count(ops, &["mov_rm"]), count(ops, &["mov_mr", "mov_mi"]), count(ops, &["call"])),
        Isa::Riscv => (count(ops, &["ld"]), count(ops, &["sd"]), count(ops, &["call"])),
    }
}

fn copy(op: &str, len: u64, volatile: bool) -> String {
    format!("module {{\nllvm.func @f(%d: !llvm.ptr, %s: !llvm.ptr) {{\n%n = llvm.mlir.constant({len} : i64) : i64\n\"llvm.intr.{op}\"(%d, %s, %n) <{{isVolatile = {volatile}}}> : (!llvm.ptr, !llvm.ptr, i64) -> ()\nllvm.return\n}}\n}}\n")
}

/// 公共层（x86 用）：8 到 64 字节就地展开成 64 位读写，不是 8 的倍数多一次重叠的；先全读再全写，`memmove` 才对
#[test]
fn small_copies_are_expanded() {
    let isa = Isa::X86;
    for op in ["memcpy", "memmove"] {
        for (len, words) in [(8, 1), (13, 2), (64, 8)] {
            let ops = select(isa, &copy(op, len, false));
            assert_eq!(memory(isa, &ops), (words, words, 0), "{op} {len}\n{ops:?}");
            let writes: Vec<bool> = ops.iter().filter_map(|o| match memory(isa, core::slice::from_ref(o)) {
                (1, 0, 0) => Some(false),
                (0, 1, 0) => Some(true),
                _ => None,
            }).collect();
            assert!(writes.is_sorted(), "{op} {len}：读写交错\n{ops:?}");
        }
    }
}

/// 反例：不到 8 字节、超过 64 字节、volatile 的调库函数；riscv 有自己的规则，现在一律调
#[test]
fn other_copies_call_the_library() {
    for op in ["memcpy", "memmove"] {
        for (isa, len, volatile) in [(Isa::X86, 7, false), (Isa::X86, 65, false), (Isa::X86, 16, true), (Isa::Riscv, 8, false), (Isa::Riscv, 64, false)] {
            let ops = select(isa, &copy(op, len, volatile));
            assert_eq!(memory(isa, &ops), (0, 0, 1), "{isa:?} {op} {len} {volatile}\n{ops:?}");
        }
    }
}

/// `ctpop`：aarch64 用 `cnt`；x86 只用基线指令、riscv 没有 Zbb，都是 SWAR（最后一次乘 `0x0101…`），不出专门指令
#[test]
fn popcount_uses_baseline_instructions() {
    for w in [32, 64] {
        let ir = format!("module {{\nllvm.func @f(%a: i{w}) -> i{w} {{\n%r = llvm.intr.ctpop(%a) : (i{w}) -> i{w}\nllvm.return %r : i{w}\n}}\n}}\n");
        assert_eq!(count(&select(Isa::Aarch64, &ir), &["cnt"]), 1, "i{w}");
        for (isa, mul) in [(Isa::X86, "imul"), (Isa::Riscv, "mul")] {
            let ops = select(isa, &ir);
            assert_eq!((count(&ops, &["popcnt", "cpop"]), count(&ops, &[mul])), (0, 1), "{isa:?} i{w}\n{ops:?}");
        }
    }
}
