# 扩展 mliruno

mliruno 的设计目标是**从外部扩展**。新的指令集、厂商扩展、自定义优化——都可以放在你自己的 crate 里，
依赖已发布的 mliruno crate，不用 fork 也不用改仓库。

之所以可行，是因为每个扩展点都是*往你自己持有的值里登记*：

| 想加的 | 要写的 | 登记到 |
| --- | --- | --- |
| op | 带 `#[mlir::op]` 的结构体 | `Dialect`（`register_op` / `register_asm` / `register_mc`） |
| 方言 | 带 `#[mlir::dialect]` 的结构体 | `Dialects` 集合 |
| op 的访存 | `traits(Reads(..))` 或 `impl MemAccess` | 不用登记，它是 op 的一部分 |
| op 的行为（折叠、跳转……） | `impl Fold for MyOp` 等 | pass 实例里的表（`canon.behaviors_mut().fold_mut().add::<MyOp>()`） |
| 改写规则 | `impl Rule for MyRule` | `RuleTable`（`canonicalize.rules_mut().add(MyRule)`） |
| pass | `impl Pass for MyPass` | `PassManager`（`.add(MyPass)`） |
| 一种输出 | `impl Target for MyFormat` | 不用登记：直接对 `OsFile` 或 `Memory` 调 `emit` |

新的**目标文件架构**（`impl ElfArch` / `LinkArch`，经 `ElfWriter::new`、`Linker::for_arch`、`JitEngine::for_arch` 使用）与定义**全局数据**的 op（`impl GlobalData`，经 `ObjectBuilder::data_mut().add` 登记）也一样在自己的 crate 里加，见[目标与容器](targets.md)。

没有全局注册表，没有 `inventory` 式的链接期收集，也没有动态插件加载：你在入口把这些值建好交给库。一切由编译器检查。

## 一个典型的外置 crate

```text
my-isa/
  Cargo.toml
  src/
    lib.rs
    dialect/
      mod.rs          #[mlir::dialect("myisa")] + MyIsaDialect::all()
      reg.rs          寄存器类（impl Reg）
      fixup.rs        fixup 种类 + Fixups::apply
      add.rs          一个 op 一个文件
      ld.rs
      ...
    behaviors.rs      为自己的 op 实现 Fold / Rule
    passes/
      select.rs       llvm → myisa 选指令（impl Pass）
    main.rs           入口：建 Dialects + PassManager，选执行器
```

```toml
[dependencies]
mliruno = { version = "=0.3.23", features = ["dialect-riscv"] }   # 用到哪个架构点名哪个，缺省都不带
```

只需要依赖 `mliruno`。`#[mlir::op]`、`#[mlir::dialect]` 等宏生成的代码引用 `::mliruno::format::..` 与 `::mliruno::context::..`，
经聚合包解析。不要直接依赖 `mlirformat`、`mlircontext` 或 `mlirformat-macros`；宏经 `mliruno::format::mlir` 引用。

## 经验法则

- **不要绕开 op 宏。** 从结构体建 op（`Default` + 字段赋值），由宏生成的 `Op::state` 排布 operand；永远不要手拼 `Operation`。
- **trait 是位，行为是表。** 有 / 无的性质用 `traits(..)`；"怎么做"写成行为实现，登记进需要它的 pass。
- **接收执行器，从不自己选。** 你的 pass 收到 `&dyn Exec`；只有你的 `main` 选 `SingleThreadExecutor` 或 `MultiThreadExecutor`。
- **不用锁、不用全局变量。** pass 会在不同 op 上并发运行。
- **一个 op 一个文件，逐个写出。** 不要用 `macro_rules!` 包装 `#[mlir::op]`。用脚本按模板生成文件没问题。

后面各章逐个介绍扩展点：

- [op 与方言](ops.md)
- [机器指令 op：asmfmt 与 mcfmt](machine-ops.md)
- [行为与改写规则](behaviors.md)
- [编写 pass](passes.md)
- [目标与容器](targets.md)
