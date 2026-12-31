# 作为库使用

只依赖聚合包：

```toml
[dependencies]
mliruno = { version = "=0.4.0-stage.2", features = ["dialect-riscv"] }   # 用到哪个架构点名哪个，缺省都不带
```

一切都经短名 `mliruno::{context, format, pass, target}` 访问。

## 1. 注册方言

`Dialects` 集合存放要读写的方言。便利宏 `dialect!` 给出注册了**全部** op 的方言；也可以逐个 op 构建方言。

```rust
use mliruno::context::Context;
use mliruno::format::{dialect, Dialects};

let mut dialects = Dialects::new();
dialects.add(dialect!(Builtin));
dialects.add(dialect!(Func));
dialects.add(dialect!(Arith));
dialects.add(dialect!(Scf));

let mut ctx = Context::new();
dialects.declare_traits(&mut ctx);   // 填好 ctx.has_trait 用的 trait 位图
```

只注册需要的 op，查找更小，意外的 op 也会明确报错：

```rust
use mliruno::format::Dialect as _;
use mliruno::format::dialects::arith::{ArithDialect, AddI, Constant};

let mut arith = ArithDialect::default();   // 空表
arith.register_op::<AddI>();
arith.register_op::<Constant>();
dialects.add(arith);
```

## 2. 选执行器（只在这里）

```rust
use functable::MultiThreadExecutor;

let exec = MultiThreadExecutor::default();   // 只要一个线程：MultiThreadExecutor::from(NonZeroUsize::MIN)
```

库从不自己选执行器。在入口选一个，往下传。

## 3. 解析、变换、打印

```rust
use mliruno::pass::{Behaviors, Canonicalize, CommonSubexpressionElimination, PassManager};

let src = std::fs::read_to_string("input.mlir")?;
let mut ssa = dialects.parse((&exec, &ctx), &src)?;          // SsaCfg 借用 `src`

let pm = PassManager::on("func.func")
    .add(Canonicalize::new())
    .add(CommonSubexpressionElimination::new());
let behaviors = Behaviors::upstream(&dialects);              // 各 pass 共用
pm.run(&exec, &dialects, &behaviors, &mut ssa)?;             // 各 func.func 并行

let text = dialects.print((&exec, &ctx), &ssa, /* generic */ false);
```

## 4. 查看与修改 IR

```rust
use mliruno::format::dialects::arith::AddI;

// 所有 op：顶层 op 以及嵌套在其中的全部 op，前序
let ops: Vec<_> = ssa.block(ssa.top()).ops().flat_map(|top| ssa.op(top).preorder()).collect();
for op in ops {
    if let Some(mut add) = ssa.op(op).get::<AddI>() {
        std::mem::swap(&mut add.lhs, &mut add.rhs);
        ssa.op_mut(op).update(&add)?;          // 原地写回
    }
}
```

> 遍历接口都在句柄上：`ssa.op(op)`、`ssa.value(v)`、`ssa.block(b)`、`ssa.region(r)` 以及各自的 `_mut` 版本。
> 见 `mliruno::format` 里 `OpRef`、`ValueRef`、`BlockRef`、`RegionRef` 的 rustdoc。

## 5. 汇编与机器码

目标方言以 region 为单位读写汇编和机器码：

```rust
let ops = dialects.parse_asm("aarch64", &ctx, &mut ssa, region, "add x0, x1, #16\nret\n")?;
let asm = dialects.print_asm(&ctx, &ssa, region)?;
let mc  = dialects.print_mc(&ctx, &ssa, region, /* 循环对齐字节数 */ 0)?;   // 字节 + 未解析的符号 fixup
```

## 6. 写出目标文件或可执行文件

```rust
use mliruno::target::{Aarch64, AsmText, ElfObject, ElfWriter, Linker, Memory, Module, ObjectBuilder, OsFile, Target};

// 目标文件，逐个函数写出：
let builder = ObjectBuilder::new();
let module = Module::new(&dialects, &ctx, &ssa, ssa.top());
ElfObject::new(ElfWriter::new(Aarch64::new()), &builder, module).emit(&mut OsFile::create("out.o")?, &exec)?;

// 汇编文本，写进内存：
let mut text = Memory::new();
AsmText::new(Module::new(&dialects, &ctx, &ssa, ssa.top())).emit(&mut text, &exec)?;

// 静态链接：
let mut l = Linker::new(Aarch64::new());
l.add_elf("out.o", std::fs::read("out.o")?)?;
l.emit(&mut OsFile::create("a.out")?, &exec)?;
```

走到这一步，IR 里必须全是机器指令，而且寄存器已经分配好；先跑选指令和寄存器分配。

错误类型：`ParseError`、`PrintError`、`SsaError`（format）、`PassError`（pass）、`TargetError`（target）。
`SsaError` 没有实现 `std::error::Error`，要用 `?` 转成装箱错误得先自己转换。
