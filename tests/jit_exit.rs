//! 猜错后退回解释器（SPEC 8.5.4）：llvm 方言写的快路假定整数加法不溢出，溢出时跳到冷块，把活值写进缓冲区、返回出口编号；
//! 这里的“解释器”按出口表读出活值，用大整数接着算。真的在本机执行
#![cfg(any(
    all(feature = "dialect-aarch64", target_arch = "aarch64"),
    all(feature = "dialect-x86", target_arch = "x86_64"),
    all(feature = "dialect-riscv", target_arch = "riscv64")
))]
#![cfg(any(target_os = "macos", target_os = "linux"))]

use std::num::NonZeroUsize;

use functable::MultiThreadExecutor;
use mliruno::context::{Context, StaticSingleAssignment};
use mliruno::format::dialects::builtin::ModuleOp;
use mliruno::format::Dialects;
use mliruno::format::dialects::builtin::BuiltinDialect;
use mliruno::format::dialects::llvm::LlvmDialect;
use mliruno::pass::{Behaviors, PassCx, PassManager};
use mliruno::target::{CodeId, CodeState, Dependency, DependsOn, ElfObject, ElfWriter, Exit, ExitType, ExitValue, JitEngine, Module, ObjectBuilder};

#[cfg(target_arch = "aarch64")]
use mliruno::{format::dialects::aarch64::Aarch64 as Isa, pass::{Aarch64RegAlloc as RegAlloc, LlvmToAarch64 as Select}, target::Aarch64 as Machine};
#[cfg(target_arch = "riscv64")]
use mliruno::{format::dialects::riscv::{Riscv, Rv64}, pass::{LlvmToRiscv as Select, RiscvRegAlloc}, target::Riscv as Machine};
#[cfg(target_arch = "x86_64")]
use mliruno::{format::dialects::x86::{Bits64, X86}, pass::{LlvmToX86 as Select, X86RegAlloc as RegAlloc}, target::X86_64 as Machine};

#[cfg(target_arch = "x86_64")]
type Isa = X86<Bits64>;
#[cfg(target_arch = "riscv64")]
type Isa = Riscv<Rv64>;
#[cfg(target_arch = "riscv64")]
type RegAlloc = RiscvRegAlloc<Rv64>;

/// 代码返回的两个字：出口编号（0 为正常返回）与正常返回时的结果（从出口出来时没有意义）
#[repr(C)]
struct Outcome {
    exit: u64,
    value: i64,
}

type Buffer = [u64; 4];

const ADD_EXIT: u32 = 1;
const SUM_EXIT: u32 = 2;

/// `add(a, b, buf)`：a + b，溢出从 1 号出口出去，活值是两个操作数
const ADD: &str = r#"module {
  llvm.func @add(%a: i64, %b: i64, %buf: !llvm.ptr) -> !llvm.struct<(i64, i64)> {
    %s = "llvm.intr.sadd.with.overflow"(%a, %b) : (i64, i64) -> !llvm.struct<(i64, i1)>
    %v = llvm.extractvalue %s[0] : !llvm.struct<(i64, i1)>
    %o = llvm.extractvalue %s[1] : !llvm.struct<(i64, i1)>
    llvm.cond_br %o, ^exit, ^done
  ^done:
    %0 = llvm.mlir.constant(0 : i64) : i64
    %u = llvm.mlir.undef : !llvm.struct<(i64, i64)>
    %r0 = llvm.insertvalue %0, %u[0] : !llvm.struct<(i64, i64)>
    %r1 = llvm.insertvalue %v, %r0[1] : !llvm.struct<(i64, i64)>
    llvm.return %r1 : !llvm.struct<(i64, i64)>
  ^exit:
    llvm.store %a, %buf : i64, !llvm.ptr
    %p = llvm.getelementptr %buf[8] : (!llvm.ptr) -> !llvm.ptr, i8
    llvm.store %b, %p : i64, !llvm.ptr
    %1 = llvm.mlir.constant(1 : i64) : i64
    %u2 = llvm.mlir.undef : !llvm.struct<(i64, i64)>
    %x0 = llvm.insertvalue %1, %u2[0] : !llvm.struct<(i64, i64)>
    %x1 = llvm.insertvalue %1, %x0[1] : !llvm.struct<(i64, i64)>
    llvm.return %x1 : !llvm.struct<(i64, i64)>
  }
}
"#;

/// `add` 的通用版：什么也不假定，总从 1 号出口交给解释器
const ADD_GENERIC: &str = r#"module {
  llvm.func @add_generic(%a: i64, %b: i64, %buf: !llvm.ptr) -> !llvm.struct<(i64, i64)> {
    llvm.store %a, %buf : i64, !llvm.ptr
    %p = llvm.getelementptr %buf[8] : (!llvm.ptr) -> !llvm.ptr, i8
    llvm.store %b, %p : i64, !llvm.ptr
    %1 = llvm.mlir.constant(1 : i64) : i64
    %u = llvm.mlir.undef : !llvm.struct<(i64, i64)>
    %x0 = llvm.insertvalue %1, %u[0] : !llvm.struct<(i64, i64)>
    %x1 = llvm.insertvalue %1, %x0[1] : !llvm.struct<(i64, i64)>
    llvm.return %x1 : !llvm.struct<(i64, i64)>
  }
}
"#;

/// `sum(p, n, step, buf)`：p[0] + … + p[n-1]，同时 w = step 累加 n 次（只为循环里有浮点活值），返回和。
/// 溢出从 2 号出口出去，活值是：没加进这一项的和、下标（i32）、w、指向这一项的指针
const SUM: &str = r#"module {
  llvm.func @sum(%p: !llvm.ptr, %n: i32, %step: f64, %buf: !llvm.ptr) -> !llvm.struct<(i64, i64)> {
    %z = llvm.mlir.constant(0 : i64) : i64
    %i0 = llvm.mlir.constant(0 : i32) : i32
    %i1 = llvm.mlir.constant(1 : i32) : i32
    %f0 = llvm.mlir.constant(0.0 : f64) : f64
    %u = llvm.mlir.undef : !llvm.struct<(i64, i64)>
    llvm.br ^head(%z, %i0, %f0, %p : i64, i32, f64, !llvm.ptr)
  ^head(%acc: i64, %i: i32, %w: f64, %q: !llvm.ptr):
    %more = llvm.icmp "slt" %i, %n : i32
    llvm.cond_br %more, ^body, ^done
  ^body:
    %x = llvm.load %q : !llvm.ptr -> i64
    %s = "llvm.intr.sadd.with.overflow"(%acc, %x) : (i64, i64) -> !llvm.struct<(i64, i1)>
    %v = llvm.extractvalue %s[0] : !llvm.struct<(i64, i1)>
    %o = llvm.extractvalue %s[1] : !llvm.struct<(i64, i1)>
    llvm.cond_br %o, ^exit, ^next
  ^next:
    %j = llvm.add %i, %i1 : i32
    %w1 = llvm.fadd %w, %step : f64
    %q1 = llvm.getelementptr %q[8] : (!llvm.ptr) -> !llvm.ptr, i8
    llvm.br ^head(%v, %j, %w1, %q1 : i64, i32, f64, !llvm.ptr)
  ^done:
    %r0 = llvm.insertvalue %z, %u[0] : !llvm.struct<(i64, i64)>
    %r1 = llvm.insertvalue %acc, %r0[1] : !llvm.struct<(i64, i64)>
    llvm.return %r1 : !llvm.struct<(i64, i64)>
  ^exit:
    llvm.store %acc, %buf : i64, !llvm.ptr
    %b8 = llvm.getelementptr %buf[8] : (!llvm.ptr) -> !llvm.ptr, i8
    llvm.store %i, %b8 : i32, !llvm.ptr
    %b16 = llvm.getelementptr %buf[16] : (!llvm.ptr) -> !llvm.ptr, i8
    llvm.store %w, %b16 : f64, !llvm.ptr
    %b24 = llvm.getelementptr %buf[24] : (!llvm.ptr) -> !llvm.ptr, i8
    llvm.store %q, %b24 : !llvm.ptr, !llvm.ptr
    %2 = llvm.mlir.constant(2 : i64) : i64
    %x0 = llvm.insertvalue %2, %u[0] : !llvm.struct<(i64, i64)>
    %x1 = llvm.insertvalue %2, %x0[1] : !llvm.struct<(i64, i64)>
    llvm.return %x1 : !llvm.struct<(i64, i64)>
  }
}
"#;

/// 本机架构
fn machine() -> Machine {
    #[cfg(target_arch = "riscv64")]
    return Machine::rv64(Machine::RVC | Machine::FLOAT_ABI_DOUBLE);
    #[cfg(not(target_arch = "riscv64"))]
    Machine::default()
}

fn new_jit() -> JitEngine {
    JitEngine::new(machine()).unwrap()
}

/// 把 llvm 方言的模块 `ir` 编成本机代码装进 `jit`；一个模块装成一块
fn compile(jit: &mut JitEngine, ir: &str) -> CodeId {
    let exec = MultiThreadExecutor::from(NonZeroUsize::MIN);
    let mut ds = Dialects::new();
    ds.add(Isa::default());
    ds.add(BuiltinDialect::all());
    ds.add(LlvmDialect::all());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let mut cfg = ds.parse((&exec, &ctx), ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(Select::new()).add(RegAlloc::new()).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    let top = ssa.cfg().top();
    let module = ssa.block(top).ops().find(|&o| ssa.op(o).is::<ModuleOp>()).unwrap();
    let body = ssa.region(ssa.op(module).regions()[0]).blocks()[0];
    let b = ObjectBuilder::new();
    let obj = ElfObject::new(ElfWriter::new(machine()), &b, Module::new(&ds, &ctx, &ssa, body));
    let ids = jit.add(&exec, &obj, &|_| None).unwrap();
    assert_eq!(ids.len(), 1);
    ids[0]
}

/// 装入 `add` 和它的出口表
fn compile_add(jit: &mut JitEngine) -> CodeId {
    let id = compile(jit, ADD);
    jit.cache().add_exit(id, add_exit()).unwrap();
    id
}

fn add_exit() -> Exit {
    Exit::new(ADD_EXIT).value(ExitValue::new(0, ExitType::Int(64))).value(ExitValue::new(8, ExitType::Int(64)))
}

fn call_add(jit: &JitEngine, a: i64, b: i64, buf: &mut Buffer) -> Outcome {
    let addr = jit.function("add").unwrap().addr() as usize;
    // SAFETY: 装进去的 `add` 就是这个签名，只写缓冲区的前 16 字节
    let f = unsafe { core::mem::transmute::<usize, extern "C" fn(i64, i64, *mut Buffer) -> Outcome>(addr) };
    f(a, b, buf)
}

/// 按出口表从缓冲区读出的一个活值
#[derive(Debug, Clone, Copy, PartialEq)]
enum Live {
    Int(i64),
    Float(f64),
    Ptr(u64),
}

fn read(exit: &Exit, buf: &Buffer) -> Vec<Live> {
    let bytes: Vec<u8> = buf.iter().flat_map(|w| w.to_ne_bytes()).collect();
    let word = |at: usize| u64::from_ne_bytes(bytes[at..at + 8].try_into().unwrap());
    let half = |at: usize| i32::from_ne_bytes(bytes[at..at + 4].try_into().unwrap());
    let one = |v: &ExitValue| match (v.offset() as usize, v.ty()) {
        (at, ExitType::Int(64)) => Live::Int(word(at).cast_signed()),
        (at, ExitType::Int(32)) => Live::Int(half(at).into()),
        (at, ExitType::Float(64)) => Live::Float(f64::from_bits(word(at))),
        (at, ExitType::Ptr) => Live::Ptr(word(at)),
        (_, ty) => panic!("没用到的类型 {ty:?}"),
    };
    exit.values().iter().map(one).collect()
}

const UNTOUCHED: Buffer = [0xAAAA_AAAA_AAAA_AAAA; 4];

/// “解释器”执行 a + b：先跑编译出的代码，从出口出来就按大整数算
fn add(jit: &mut JitEngine, id: CodeId, a: i64, b: i64) -> (i128, bool) {
    let mut buf = UNTOUCHED;
    let r = call_add(jit, a, b, &mut buf);
    if r.exit == 0 {
        assert_eq!(buf, UNTOUCHED, "快路不写缓冲区");
        return (r.value.into(), false);
    }
    let live = read(jit.cache().exit(id, r.exit as u32).unwrap(), &buf);
    assert_eq!(live, [Live::Int(a), Live::Int(b)]);
    let [Live::Int(x), Live::Int(y)] = live[..] else { unreachable!() };
    (i128::from(x) + i128::from(y), true)
}

#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn overflow_leaves_with_both_operands() {
    let mut jit = new_jit();
    let id = compile_add(&mut jit);
    for (a, b) in [(0, 0), (2, 3), (-5, 5), (i64::MAX, 0), (i64::MAX - 1, 1), (i64::MIN, 0), (i64::MIN + 1, -1), (i64::MAX, i64::MIN)] {
        assert_eq!(add(&mut jit, id, a, b), (i128::from(a) + i128::from(b), false), "{a} + {b} 不溢出");
    }
    for (a, b) in [(i64::MAX, 1), (1, i64::MAX), (i64::MAX, i64::MAX), (i64::MIN, -1), (-1, i64::MIN), (i64::MIN, i64::MIN)] {
        assert_eq!(add(&mut jit, id, a, b), (i128::from(a) + i128::from(b), true), "{a} + {b} 溢出");
    }
}

/// 循环中途退出：活值有整数（64、32 位）、浮点、指针，解释器从那一项接着算完
#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn a_loop_is_resumed_where_it_left() {
    let mut jit = new_jit();
    let id = compile(&mut jit, SUM);
    let exit = [(0, ExitType::Int(64)), (8, ExitType::Int(32)), (16, ExitType::Float(64)), (24, ExitType::Ptr)];
    jit.cache().add_exit(id, exit.iter().fold(Exit::new(SUM_EXIT), |e, &(at, ty)| e.value(ExitValue::new(at, ty)))).unwrap();
    let addr = jit.function("sum").unwrap().addr() as usize;
    // SAFETY: 装进去的 `sum` 就是这个签名，只读 `n` 项、只写缓冲区
    let sum = unsafe { core::mem::transmute::<usize, extern "C" fn(*const i64, i32, f64, *mut Buffer) -> Outcome>(addr) };
    let whole = |xs: &[i64]| xs.iter().map(|&x| i128::from(x)).sum::<i128>();

    let mut buf = UNTOUCHED;
    for xs in [&[][..], &[1, 2, 3], &[i64::MAX, -1, 1], &[i64::MIN, i64::MAX]] {
        let r = sum(xs.as_ptr(), xs.len() as i32, 0.5, &mut buf);
        assert_eq!((r.exit, i128::from(r.value), buf), (0, whole(xs), UNTOUCHED), "{xs:?}");
    }
    for (xs, at) in [(&[i64::MAX, 1][..], 1), (&[5, i64::MAX - 5, 0, 7, i64::MAX, -3], 3), (&[-1, -1, i64::MIN, 9], 2)] {
        let r = sum(xs.as_ptr(), xs.len() as i32, 0.5, &mut buf);
        assert_eq!(r.exit, u64::from(SUM_EXIT));
        let live = read(jit.cache().exit(id, SUM_EXIT).unwrap(), &buf);
        let so_far: i64 = xs[..at].iter().sum();
        assert_eq!(live, [Live::Int(so_far), Live::Int(at as i64), Live::Float(at as f64 * 0.5), Live::Ptr(&raw const xs[at] as u64)], "{xs:?}");
        assert_eq!(i128::from(so_far) + whole(&xs[at..]), whole(xs));
    }
}

/// 编译 `add` 时的前提失效：之后的调用都进通用版，不再进旧代码；不相关的块照常
#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn a_broken_premise_sends_calls_to_the_generic_code() {
    let mut jit = new_jit();
    let generic = compile(&mut jit, ADD_GENERIC);
    let fast = compile_add(&mut jit);
    let sum = compile(&mut jit, SUM);
    let premise = |n| DependsOn::Premise(n);
    jit.cache().add_exit(generic, add_exit()).unwrap();
    jit.cache().add_dependency(Dependency::new(fast, premise(1)));
    jit.cache().add_dependency(Dependency::new(sum, premise(2)));
    let redirect = jit.function("add_generic").unwrap().addr();

    assert!(jit.cache().invalidate(&premise(3), redirect).is_empty());
    assert_eq!(add(&mut jit, fast, 2, 3), (5, false), "没人依赖的前提失效，不影响");
    assert_eq!(jit.cache().invalidate(&premise(1), redirect), [fast]);
    assert_eq!(add(&mut jit, generic, 2, 3), (5, true), "旧代码会从快路返回，这里总从出口出来");
    assert_eq!((jit.cache().state(fast), jit.cache().state(sum)), (Some(CodeState::NotEntrant), Some(CodeState::Live)));

    // 旧代码退役、释放之后重编一份，又走快路
    jit.cache().retire(fast);
    assert_eq!(jit.cache().collect().len(), 1);
    assert_eq!(add(&mut jit, generic, 2, 3), (5, true));
    let again = compile_add(&mut jit);
    assert_eq!(add(&mut jit, again, 2, 3), (5, false));
    assert_eq!(add(&mut jit, again, i64::MAX, 1), (i128::from(i64::MAX) + 1, true));
}
