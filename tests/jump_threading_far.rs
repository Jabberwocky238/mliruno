//! 跳转穿过合流块之后，合流块的参数在很远的地方才用到：中间隔着多少个块，结果都要与不优化时一样。装进 JIT 在本机真跑。
#![cfg(any(all(feature = "dialect-x86", target_arch = "x86_64"), all(feature = "dialect-aarch64", target_arch = "aarch64")))]
#![cfg_attr(miri, allow(unused))]

use std::num::NonZeroUsize;

use functable::MultiThreadExecutor;
use mliruno::context::{Context, StaticSingleAssignment};
use mliruno::format::dialects::builtin::ModuleOp;
use mliruno::format::Dialects;
use mliruno::format::dialects::{builtin::BuiltinDialect, func::FuncDialect, llvm::LlvmDialect};
use mliruno::pass::{Behaviors, JumpThreading, PassCx, PassManager};
use mliruno::target::{ElfObject, ElfWriter, JitEngine, Module, ObjectBuilder};

#[cfg(target_arch = "aarch64")]
use mliruno::{format::dialects::aarch64::Aarch64 as Isa, pass::{Aarch64RegAlloc as Alloc, LlvmToAarch64 as Select}, target::Aarch64 as Arch};
#[cfg(target_arch = "x86_64")]
use mliruno::{format::dialects::x86::X86 as Isa, pass::{LlvmToX86 as Select, X86RegAlloc as Alloc}, target::X86_64 as Arch};

/// 只用调用线程的执行器
fn one_thread() -> MultiThreadExecutor {
    MultiThreadExecutor::from(NonZeroUsize::MIN)
}

#[cfg(target_arch = "aarch64")]
fn arch() -> Arch {
    Arch::new()
}

#[cfg(target_arch = "x86_64")]
fn arch() -> Arch {
    Arch
}

/// @f(%c, %x, %d, %y)：%c 非零时判别值是常量 0、载荷是 %x；为零时判别值是 %d、载荷是 %y。合流后判别值为 0 就隔 `far` 个块
/// 返回 `result`，否则返回 -1
fn module(far: usize, result: &str) -> String {
    let chain: String = (0..far).map(|i| format!("llvm.br ^c{i}\n^c{i}:\n")).collect();
    format!(
        "module {{
llvm.func @f(%c: i64, %x: i64, %d: i64, %y: i64) -> i64 {{
%z = llvm.mlir.constant(0 : i64) : i64
%m = llvm.mlir.constant(-1 : i64) : i64
%n = llvm.icmp \"ne\" %c, %z : i64
llvm.cond_br %n, ^b1, ^b2
^b1:
llvm.br ^b3(%z, %x : i64, i64)
^b2:
llvm.br ^b3(%d, %y : i64, i64)
^b3(%k: i64, %v: i64):
%ok = llvm.icmp \"eq\" %k, %z : i64
llvm.cond_br %ok, ^b4, ^b5
^b4:
{chain}llvm.return {result} : i64
^b5:
llvm.return %m : i64
}}
}}
"
    )
}

fn run(ir: &str, optimize: bool, args: [u64; 4]) -> u64 {
    let mut ds = Dialects::new();
    ds.add(<Isa>::default());
    ds.add(FuncDialect::all());
    ds.add(BuiltinDialect::all());
    ds.add(LlvmDialect::all());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let mut cfg = ds.parse((&one_thread(), &ctx), ir).unwrap_or_else(|e| panic!("{e}"));
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let pm = if optimize { PassManager::new().add(JumpThreading::new()) } else { PassManager::new() };
    pm.add(Select::new()).add(Alloc::new()).run((&one_thread(), PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap_or_else(|e| panic!("{e}"));
    let m = ssa.block(ssa.cfg().top()).ops().find(|&o| ssa.op(o).is::<ModuleOp>()).unwrap();
    let body = ssa.region(ssa.op(m).regions()[0]).blocks()[0];
    let b = ObjectBuilder::new();
    let obj = ElfObject::new(ElfWriter::new(arch()), &b, Module::new(&ds, &ctx, &ssa, body));
    let mut jit = JitEngine::new(arch()).unwrap();
    jit.add(&one_thread(), &obj, &|_: &str| None).unwrap();
    // SAFETY: 装进去的 f 收四个 i64、返回 i64
    let f = unsafe { core::mem::transmute::<usize, extern "C" fn(u64, u64, u64, u64) -> u64>(jit.function("f").unwrap().addr() as usize) };
    let [c, x, d, y] = args;
    f(c, x, d, y)
}

/// 载荷走三条路：穿过去的、照常合流的、判别值不为 0 的
#[track_caller]
fn check(far: usize, result: &str, want: [u64; 3]) {
    let ir = module(far, result);
    for (args, want) in [[1, 11, 5, 22], [0, 11, 0, 22], [0, 11, 5, 22]].into_iter().zip(want) {
        for optimize in [false, true] {
            assert_eq!(run(&ir, optimize, args), want, "隔 {far} 个块，返回 {result}，参数 {args:?}，优化 {optimize}");
        }
    }
}

#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn payload_used_far_below_the_merge() {
    for far in [3, 500, 600, 3000] {
        check(far, "%v", [11, 22, u64::MAX]);
    }
}

/// 对照：远处用的值不是合流块的参数，穿过去之后不用修补
#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn value_from_above_the_merge_used_far_below() {
    for far in [3, 600] {
        check(far, "%y", [22, 22, u64::MAX]);
    }
}
