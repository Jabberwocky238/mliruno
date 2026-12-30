//! 按值返回的聚合（结构体、数组、嵌套）：每种填法——全填、只填一部分、整个是 undef——都要选得出来，填过的字段调用方要原样取到。
//! 被调方与调用方都是 llvm 方言写的，装进 JIT 真的执行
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
use mliruno::pass::{Behaviors, PassCx, PassError, PassManager};
use mliruno::target::{ElfObject, ElfWriter, JitEngine, Module, ObjectBuilder};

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

/// 本机架构
fn machine() -> Machine {
    #[cfg(target_arch = "riscv64")]
    return Machine::rv64(Machine::RVC | Machine::FLOAT_ABI_DOUBLE);
    #[cfg(not(target_arch = "riscv64"))]
    Machine::default()
}

/// 选不出来时为 `Err`
fn compile(ir: &str) -> Result<JitEngine, PassError> {
    let exec = MultiThreadExecutor::from(NonZeroUsize::MIN);
    let mut ds = Dialects::new();
    ds.add(Isa::default());
    ds.add(BuiltinDialect::all());
    ds.add(LlvmDialect::all());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let mut cfg = ds.parse((&exec, &ctx), ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(Select::new()).add(RegAlloc::new()).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa)?;
    let top = ssa.cfg().top();
    let module = ssa.block(top).ops().find(|&o| ssa.op(o).is::<ModuleOp>()).unwrap();
    let body = ssa.region(ssa.op(module).regions()[0]).blocks()[0];
    let b = ObjectBuilder::new();
    let obj = ElfObject::new(ElfWriter::new(machine()), &b, Module::new(&ds, &ctx, &ssa, body));
    let mut jit = JitEngine::new(machine()).unwrap();
    jit.add(&exec, &obj, &|_| None).unwrap();
    Ok(jit)
}

/// 一种聚合：类型，各叶子的（位置，类型）
struct Shape {
    ty: &'static str,
    leaves: &'static [(&'static str, &'static str)],
}

/// 寄存器放得下（三种架构都是）
const SMALL: [Shape; 6] = [
    Shape { ty: "!llvm.struct<(i64, i64)>", leaves: &[("0", "i64"), ("1", "i64")] },
    Shape { ty: "!llvm.struct<(i64, f64)>", leaves: &[("0", "i64"), ("1", "f64")] },
    Shape { ty: "!llvm.struct<(f64, i32)>", leaves: &[("0", "f64"), ("1", "i32")] },
    Shape { ty: "!llvm.array<2 x i64>", leaves: &[("0", "i64"), ("1", "i64")] },
    Shape { ty: "!llvm.struct<(struct<(i32, f64)>, i64)>", leaves: &[("0, 0", "i32"), ("0, 1", "f64"), ("1", "i64")] },
    Shape { ty: "!llvm.struct<(struct<(array<1 x i32>, struct<(f64)>)>, i64)>", leaves: &[("0, 0, 0", "i32"), ("0, 1, 0", "f64"), ("1", "i64")] },
];

/// 三个、五个字：riscv64 的返回寄存器（两个）放不下，经调用方给的内存返回
const MEDIUM: Shape = Shape { ty: "!llvm.struct<(i64, struct<(i64, f64)>, i64)>", leaves: &[("0", "i64"), ("1, 0", "i64"), ("1, 1", "f64"), ("2", "i64")] };

/// 哪种架构的返回寄存器都放不下
const LARGE: Shape = Shape {
    ty: "!llvm.struct<(array<9 x i64>, i32)>",
    leaves: &[("0, 0", "i64"), ("0, 1", "i64"), ("0, 2", "i64"), ("0, 3", "i64"), ("0, 4", "i64"), ("0, 5", "i64"), ("0, 6", "i64"), ("0, 7", "i64"), ("0, 8", "i64"), ("1", "i32")],
};

impl Shape {
    /// 模块：`make(src)` 从 `src` 读出 `filled` 里的叶子、填进聚合返回，其余的留着 `start`（undef / poison）；
    /// `run(src, dst)` 调它，把这些叶子写到 `dst`。第 i 个叶子在第 i 个 8 字节里
    fn module(&self, start: &str, filled: &[usize]) -> String {
        let ty = self.ty;
        let slot = |base: &str, i: usize| format!("    %{base}{i} = llvm.getelementptr %{base}[{}] : (!llvm.ptr) -> !llvm.ptr, i8\n", 8 * i);
        let mut make = format!("    %u = llvm.mlir.{start} : {ty}\n");
        let mut run = format!("    %r = llvm.call @make(%src) : (!llvm.ptr) -> {ty}\n");
        let mut last = String::from("%u");
        for &i in filled {
            let (at, leaf) = self.leaves[i];
            make += &slot("src", i);
            make += &format!("    %v{i} = llvm.load %src{i} : !llvm.ptr -> {leaf}\n    %x{i} = llvm.insertvalue %v{i}, {last}[{at}] : {ty}\n");
            last = format!("%x{i}");
            run += &slot("dst", i);
            run += &format!("    %v{i} = llvm.extractvalue %r[{at}] : {ty}\n    llvm.store %v{i}, %dst{i} : {leaf}, !llvm.ptr\n");
        }
        format!("module {{\n  llvm.func @make(%src: !llvm.ptr) -> {ty} {{\n{make}    llvm.return {last} : {ty}\n  }}\n  llvm.func @run(%src: !llvm.ptr, %dst: !llvm.ptr) {{\n{run}    llvm.return\n  }}\n}}\n")
    }

    /// 编译、执行一种填法，核对填过的叶子都传到了
    fn check(&self, start: &str, filled: &[usize]) {
        let ir = self.module(start, filled);
        let jit = compile(&ir).unwrap_or_else(|e| panic!("{e:?}\n{ir}"));
        let addr = jit.function("run").unwrap().addr() as usize;
        // SAFETY: 装进去的 `run` 就是这个签名，只读写各自的前 `leaves.len()` 个字
        let run = unsafe { core::mem::transmute::<usize, extern "C" fn(*const u64, *mut u64)>(addr) };
        let src: Vec<u64> = (0..self.leaves.len() as u64).map(|i| 0x0123_4567_89AB_CDEF ^ (i + 1).wrapping_mul(0x1111_0000_1111)).collect();
        let mut dst = vec![0; src.len()];
        run(src.as_ptr(), dst.as_mut_ptr());
        let want: Vec<u64> = (0..src.len())
            .map(|i| match (filled.contains(&i), self.leaves[i].1) {
                (false, _) => 0,
                (true, "i32") => src[i] & 0xFFFF_FFFF,
                (true, _) => src[i],
            })
            .collect();
        assert_eq!(dst, want, "{ir}");
    }

    /// 全部填法（每个叶子填或不填）
    fn check_all(&self) {
        for mask in 0..1usize << self.leaves.len() {
            let filled: Vec<usize> = (0..self.leaves.len()).filter(|i| mask >> i & 1 == 1).collect();
            for start in ["undef", "poison"] {
                self.check(start, &filled);
            }
        }
    }
}

#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn every_way_to_fill_an_aggregate_in_registers() {
    SMALL.iter().for_each(Shape::check_all);
}

/// 一部分架构上经内存返回
#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn every_way_to_fill_an_aggregate_of_four_fields() {
    MEDIUM.check_all();
}

/// 大的经内存返回：riscv64 有；aarch64、x86-64 还没做，不管填了多少都要报错
#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn a_large_aggregate_returns_through_memory_or_is_refused() {
    for filled in [&[][..], &[3], &[0, 8, 9], &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]] {
        if cfg!(target_arch = "riscv64") {
            LARGE.check("undef", filled);
        } else {
            assert!(compile(&LARGE.module("undef", filled)).is_err());
        }
    }
}

/// 子聚合先单独拼好再整个插进去；后插的盖过先插的
#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn a_partial_part_inserted_whole() {
    let ir = "module {
  llvm.func @make(%a: i64, %b: i64) -> !llvm.struct<(struct<(i64, i64)>, i64)> {
    %i = llvm.mlir.undef : !llvm.struct<(i64, i64)>
    %i1 = llvm.insertvalue %a, %i[1] : !llvm.struct<(i64, i64)>
    %o = llvm.mlir.undef : !llvm.struct<(struct<(i64, i64)>, i64)>
    %o1 = llvm.insertvalue %b, %o[0, 1] : !llvm.struct<(struct<(i64, i64)>, i64)>
    %o2 = llvm.insertvalue %i1, %o1[0] : !llvm.struct<(struct<(i64, i64)>, i64)>
    llvm.return %o2 : !llvm.struct<(struct<(i64, i64)>, i64)>
  }
  llvm.func @run(%a: i64, %b: i64) -> i64 {
    %r = llvm.call @make(%a, %b) : (i64, i64) -> !llvm.struct<(struct<(i64, i64)>, i64)>
    %x = llvm.extractvalue %r[0, 1] : !llvm.struct<(struct<(i64, i64)>, i64)>
    llvm.return %x : i64
  }
}
";
    let jit = compile(ir).unwrap();
    // SAFETY: 装进去的 `run` 就是这个签名
    let run = unsafe { core::mem::transmute::<usize, extern "C" fn(i64, i64) -> i64>(jit.function("run").unwrap().addr() as usize) };
    assert_eq!(run(5, 6), 5);
}

/// 拆不成叶子的写法照旧报错，不能悄悄当成 undef：聚合经块参数传来；从调用结果里取出的是子聚合
#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn an_unknown_aggregate_is_refused() {
    let by_block = "module {
  llvm.func @f(%a: i64, %c: i1) -> !llvm.struct<(i64, i64)> {
    %u = llvm.mlir.undef : !llvm.struct<(i64, i64)>
    %x = llvm.insertvalue %a, %u[0] : !llvm.struct<(i64, i64)>
    llvm.cond_br %c, ^b(%x : !llvm.struct<(i64, i64)>), ^b(%u : !llvm.struct<(i64, i64)>)
  ^b(%p: !llvm.struct<(i64, i64)>):
    llvm.return %p : !llvm.struct<(i64, i64)>
  }
}
";
    assert!(compile(by_block).is_err());
    if cfg!(not(target_arch = "riscv64")) {
        let part = "module {
  llvm.func @g() -> !llvm.struct<(struct<(i64, i64)>, i64)>
  llvm.func @f() -> !llvm.struct<(i64, i64)> {
    %r = llvm.call @g() : () -> !llvm.struct<(struct<(i64, i64)>, i64)>
    %x = llvm.extractvalue %r[0] : !llvm.struct<(struct<(i64, i64)>, i64)>
    llvm.return %x : !llvm.struct<(i64, i64)>
  }
}
";
        assert!(compile(part).is_err());
    }
}

/// 只填了一部分的聚合当实参（目前只有 riscv64 按值传聚合）
#[cfg(target_arch = "riscv64")]
#[test]
fn a_partial_aggregate_as_an_argument() {
    let ir = "module {
  llvm.func @g(%s: !llvm.struct<(i64, struct<(f64, i64)>, f32, i128)>) -> i64 {
    %x = llvm.extractvalue %s[1, 1] : !llvm.struct<(i64, struct<(f64, i64)>, f32, i128)>
    llvm.return %x : i64
  }
  llvm.func @run(%a: i64) -> i64 {
    %u = llvm.mlir.undef : !llvm.struct<(i64, struct<(f64, i64)>, f32, i128)>
    %x = llvm.insertvalue %a, %u[1, 1] : !llvm.struct<(i64, struct<(f64, i64)>, f32, i128)>
    %r = llvm.call @g(%x) : (!llvm.struct<(i64, struct<(f64, i64)>, f32, i128)>) -> i64
    llvm.return %r : i64
  }
}
";
    let jit = compile(ir).unwrap();
    // SAFETY: 装进去的 `run` 就是这个签名
    let run = unsafe { core::mem::transmute::<usize, extern "C" fn(i64) -> i64>(jit.function("run").unwrap().addr() as usize) };
    assert_eq!(run(-7), -7);
}
