//! 寄存器分配（三个目标共用的 `regalloc.rs`）：从 llvm 方言选完指令再分配，看最后的汇编。
//!
//! 查的是分配器自己的约定：虚拟寄存器全部换掉；放得下就不碰栈，放不下才存、存了才取；活过调用的值不留在调用者保存的寄存器里。
#![cfg(all(feature = "dialect-aarch64", feature = "dialect-x86", feature = "dialect-riscv"))]

use std::num::NonZeroUsize;

use functable::MultiThreadExecutor;
use mlircontext::{Context, OpId, StaticSingleAssignment};
use mlirformat::dialects::{aarch64, riscv, x86};
use mlirformat::{Dialects, dialect};
use mlirpass::{Aarch64RegAlloc, Behaviors, LlvmToAarch64, LlvmToRiscv, LlvmToX86, PassManager, RiscvRegAlloc, X86RegAlloc};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Isa {
    Aarch64,
    X86,
    Riscv,
}

const ALL: [Isa; 3] = [Isa::Aarch64, Isa::X86, Isa::Riscv];

/// 模块 `ir` 选指令、分配寄存器之后，函数 `f` 的 IR 文字与汇编
fn allocate(isa: Isa, ir: &str) -> (String, String) {
    let exec = MultiThreadExecutor::from(NonZeroUsize::MIN);
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Llvm));
    let mut pm = PassManager::new();
    let ns = match isa {
        Isa::Aarch64 => {
            ds.add(aarch64::Aarch64::default());
            pm = pm.add(LlvmToAarch64::new()).add(Aarch64RegAlloc::new());
            "aarch64"
        }
        Isa::X86 => {
            ds.add(x86::X86::<x86::Bits64>::default());
            pm = pm.add(LlvmToX86::new()).add(X86RegAlloc::new());
            "x86"
        }
        Isa::Riscv => {
            ds.add(riscv::Riscv::<riscv::Rv64>::default());
            pm = pm.add(LlvmToRiscv::new()).add(RiscvRegAlloc::<riscv::Rv64>::new());
            "riscv"
        }
    };
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let mut cfg = ds.parse((&exec, &ctx), ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    pm.run(&exec, &ds, &behaviors, &mut ssa).unwrap_or_else(|e| panic!("{isa:?}: {e}\n{ir}"));
    let text = ds.print((&exec, &ctx), &ssa, false);
    let tops: Vec<OpId> = ssa.block(ssa.cfg().top()).ops().collect();
    let mut asm = String::new();
    for f in tops.iter().flat_map(|&t| ssa.op(t).preorder()) {
        if let [r] = ssa.op(f).regions()
            && !ssa.op(f).name().starts_with("builtin.")
            && !ssa.region(*r).blocks().is_empty()
        {
            asm += &ds.print_asm(&ctx, &ssa, *r).unwrap_or_else(|e| panic!("{isa:?} {ns}: {e}\n{text}"));
        }
    }
    (text, asm)
}

/// 还剩几处虚拟寄存器（寄存器类型后面不带 `<编号>`）
fn virtuals(isa: Isa, text: &str) -> usize {
    let types: &[&str] = match isa {
        Isa::Aarch64 => &["!aarch64.x", "!aarch64.v"],
        Isa::X86 => &["!x86.gpr", "!x86.xmm"],
        Isa::Riscv => &["!riscv.x", "!riscv.f"],
    };
    types.iter().map(|t| text.match_indices(t).filter(|(i, _)| !text[i + t.len()..].starts_with(['<', 'm', 'r'])).count()).sum()
}

/// 对栈的（写, 读）各几条
fn stack(isa: Isa, asm: &str) -> (usize, usize) {
    let mut n = (0, 0);
    for l in asm.lines().map(str::trim) {
        let (m, rest) = l.split_once(' ').unwrap_or((l, ""));
        match isa {
            Isa::Aarch64 if rest.contains("[sp") => {
                n.0 += usize::from(m.starts_with("st")) * if m == "stp" { 2 } else { 1 };
                n.1 += usize::from(m.starts_with("ld")) * if m == "ldp" { 2 } else { 1 };
            }
            Isa::Riscv if rest.contains("(sp)") => {
                n.0 += usize::from(matches!(m, "sd" | "sw" | "fsd"));
                n.1 += usize::from(matches!(m, "ld" | "lw" | "fld"));
            }
            Isa::X86 if m == "push" => n.0 += 1,
            Isa::X86 if m == "pop" => n.1 += 1,
            Isa::X86 if rest.contains("[rsp") && m.starts_with("mov") => {
                if rest.split(',').next().is_some_and(|d| d.contains("[rsp")) { n.0 += 1 } else { n.1 += 1 }
            }
            _ => {}
        }
    }
    n
}

/// 从 `%p` 读 `n` 个数，全部读完再倒着加起来：加之前 `n` 个值同时活着
fn pressure(n: usize) -> String {
    let mut s = String::from("module {\nllvm.func @f(%p: !llvm.ptr) -> i64 {\n");
    for i in 0..n {
        s += &format!("%g{i} = llvm.getelementptr %p[{i}] : (!llvm.ptr) -> !llvm.ptr, i64\n%v{i} = llvm.load volatile %g{i} : !llvm.ptr -> i64\n");
    }
    s += &format!("%s{} = llvm.xor %v{}, %v{} : i64\n", n - 2, n - 1, n - 2);
    for i in (0..n - 2).rev() {
        s += &format!("%s{i} = llvm.sub %s{}, %v{i} : i64\n", i + 1);
    }
    s + "llvm.return %s0 : i64\n}\n}\n"
}

/// 放得下的不碰栈；放不下的要存、要取，取的不少于存的（每个存下的值后面都用到）
#[test]
fn spills_only_under_pressure() {
    for isa in ALL {
        let (text, asm) = allocate(isa, &pressure(4));
        assert_eq!(virtuals(isa, &text), 0, "{isa:?}\n{text}");
        assert_eq!(stack(isa, &asm), (0, 0), "{isa:?}\n{asm}");
        let (text, asm) = allocate(isa, &pressure(48));
        assert_eq!(virtuals(isa, &text), 0, "{isa:?}\n{text}");
        let (st, ld) = stack(isa, &asm);
        assert!(st >= 48 - 32 && ld >= st, "{isa:?} 存 {st} 取 {ld}\n{asm}");
    }
}

/// `%a` 在调用之后还用（`after`）或只在之前用
fn call(after: bool) -> String {
    let r = if after { "%r = llvm.add %c, %a : i64" } else { "%r = llvm.add %c, %c : i64" };
    format!("module {{\nllvm.func @g(i64) -> i64\nllvm.func @f(%a: i64) -> i64 {{\n%c = llvm.call @g(%a) : (i64) -> i64\n{r}\nllvm.return %r : i64\n}}\n}}\n")
}

/// 活过调用的值要占一个栈槽（自己存下，或借被调用者保存的寄存器、先存它的旧值）；不活过调用的不占
#[test]
fn values_live_across_calls_are_saved() {
    for isa in ALL {
        let (st, ld) = stack(isa, &allocate(isa, &call(true)).1);
        let (st0, ld0) = stack(isa, &allocate(isa, &call(false)).1);
        assert_eq!((st, ld), (st0 + 1, ld0 + 1), "{isa:?}");
        // x86 的返回地址由 call 自己压栈；另两个要存返回地址寄存器
        assert_eq!(st0 == 0, isa == Isa::X86, "{isa:?}");
    }
}

/// 循环头两个参数互换（并行拷贝成环）：要借一个临时位置，至少三条传送；不互换的不多传
#[test]
fn swapped_block_arguments() {
    let f = |back: &str| {
        format!("module {{\nllvm.func @f(%a: i64, %b: i64, %n: i64) -> i64 {{\n%o = llvm.mlir.constant(1 : i64) : i64\n%z = llvm.mlir.constant(0 : i64) : i64\nllvm.br ^h(%a, %b, %n : i64, i64, i64)\n^h(%x: i64, %y: i64, %i: i64):\n%j = llvm.sub %i, %o : i64\n%c = llvm.icmp \"ne\" %j, %z : i64\nllvm.cond_br %c, ^h({back}, %j : i64, i64, i64), ^e\n^e:\n%r = llvm.sub %x, %y : i64\nllvm.return %r : i64\n}}\n}}\n")
    };
    let moves = |isa: Isa, asm: &str| asm.lines().map(str::trim).filter(|l| l.starts_with("mv ") || l.starts_with("mov ") || (isa == Isa::Aarch64 && l.starts_with("add ") && l.ends_with(", #0"))).count();
    for isa in ALL {
        let swap = allocate(isa, &f("%y, %x")).1;
        let same = allocate(isa, &f("%x, %y")).1;
        assert!(moves(isa, &swap) >= moves(isa, &same) + 3, "{isa:?}\n{swap}\n----\n{same}");
    }
}

/// 汇合处的 64 位块参数 `%x`：一条边传 `narrow`（2 字节读出来再零扩展，在窄寄存器里），另一条边传 64 位的函数参数；之后传给 `@g`，
/// 活过调用，同时还有 `n` 个用得更多的值活着
fn narrow_and_wide(n: usize) -> String {
    let mut s = String::from("module {\nllvm.func @g(i64) -> ()\nllvm.func @f(%p: !llvm.ptr, %c: i1, %wide: i64) -> i64 {\n");
    for i in 0..n {
        s += &format!("%q{i} = llvm.getelementptr %p[{i}] : (!llvm.ptr) -> !llvm.ptr, i64\n%v{i} = llvm.load volatile %q{i} : !llvm.ptr -> i64\n");
    }
    s += "llvm.cond_br %c, ^a, ^m(%wide : i64)\n^a:\n%h = llvm.load %p : !llvm.ptr -> i16\n%narrow = llvm.zext %h : i16 to i64\nllvm.br ^m(%narrow : i64)\n";
    s += "^m(%x: i64):\nllvm.call @g(%x) : (i64) -> ()\n%s0 = llvm.mlir.constant(0 : i64) : i64\n";
    for i in 0..3 * n {
        s += &format!("%s{} = llvm.{} %s{i}, %v{} : i64\n", i + 1, if i < n { "sub" } else if i < 2 * n { "mul" } else { "xor" }, i % n);
    }
    s + &format!("%r = llvm.sub %s{}, %x : i64\nllvm.return %r : i64\n}}\n}}\n", 3 * n)
}

/// 共用一个栈槽的值有 `w` 也有 `x` 时按 `x` 读回：按先到的那条边的 `w` 读回会丢掉另一条边传来的高 32 位
#[test]
fn a_narrow_value_does_not_narrow_the_block_argument() {
    for n in 0..24 {
        let (_, asm) = allocate(Isa::Aarch64, &narrow_and_wide(n));
        let narrow: Vec<_> = asm.lines().filter(|l| l.starts_with("ldr w") || l.starts_with("add w") || l.starts_with("mov w")).collect();
        assert!(narrow.iter().all(|l| l.starts_with("mov w") && l.contains('#')), "{n}: {narrow:?}\n{asm}");
    }
}
