# 编写 pass

pass 是实现了 `Pass` 的结构体。它在一个 op（及其内部）上运行，并且可能被不同线程**同时**在多个 op 上调用——
所以要 `Send + Sync`，方法收 `&self`。

```rust
use mliruno::context::OpId;
use mliruno::format::{Exec, SsaCfg};
use mliruno::pass::{Pass, PassCx, PassError};

pub struct CountOps;

impl Pass for CountOps {
    fn name(&self) -> &str { "count-ops" }

    fn anchor(&self) -> Option<&str> { Some("func.func") }   // None：任意 op

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec)
        -> Result<(), PassError>
    {
        let n = ssa.preorder(op).count();
        let _ = (cx, n);
        Ok(())
    }
}
```

## 接进流水线

```rust
let pm = PassManager::on("func.func")
    .add(Canonicalize::new())
    .add(CountOps)
    .add(MySelect::new());
pm.run(PassCx::new(&ctx, &dialects), &mut ssa, &exec)?;
```

`PassManager` 也是 `Pass`；用 `nest(anchor, inner)` 组嵌套流水线。管理器把每个锚定的 op 借出、并行地在它们上面跑流水线，
所以你的 pass 每次调用看到的是一个隔离的 op，不需要任何同步。

## pass 内部的并行

`exec` 让 pass 拆分自己的工作。`split` 的用法同 `std::thread::scope`：闭包里 spawn 的任务可以借用调用方的东西，
`split` 返回时全部完成。空闲线程领走任务；任务里还可以再 `split`（嵌套并行）。

```rust
let mut parts: Vec<_> = /* 互相独立的部分，例如借出的子 op */;
exec.split(|s| {
    for p in parts.iter_mut() {
        s.spawn(move || work(p));
    }
});
```

用 `SsaCfg::lend` / `unlend`（隔离的 op）或 `fork` / `absorb`（新建的 IR）给每个任务一个自己的 `SsaCfg`。不要引入锁或原子操作。

## pass 的状态与选项

- 配置放在结构体里，运行前设好（builder 风格：`Canonicalize::new().region_simplify(RegionSimplify::Aggressive)`）。
- pass 用到的行为表是结构体字段，经 `*_mut()` 访问器暴露，让使用者登记更多 op（见[行为](behaviors.md)）。
- 不同 op 上的运行之间不共享任何可变状态。每次运行的临时数据放在 `run` 的栈上。

## 修改 IR

- 类型化访问：`ssa.get::<T>(op)`、`ssa.is::<T>(op)`。
- 写回：`ssa.update(op, &t)`（同一 op）或 `ssa.rewrite(op, &t, kind)`（A → B）。
- 新建：`ssa.create(name, t.state())` + `ssa.insert(id, At::..)`。
- 块与 region：`create_block`、`insert_block`、`insert_arg`、`blocks`、`regions`、`block_ops`。
- 使用：`uses`、`replace_all_uses`。
- 模式式的变换，优先写成登记进 `Canonicalize` 的 `Rule`，或在 `Rewriter` 之上写自己的驱动。

## 方言转换

转换（`arith_to_llvm`、`scf_to_cf`、`llvm_to_riscv`……）也是 pass。mliruno 的惯例是每对 源 → 目标 一个文件，放在
`passes/conversions/`，命名为 `<Src>To<Dst>`（如 `ArithToLlvm`）。转换先折叠源 op，再经结构体把每个 op 改写成目标 op。
新 ISA 的选指令（`llvm → myisa`）也这样写。

## 让工具能用你的 pass

`uno-opt` 按名字组装流水线。在你自己的工具里同样把名字映射到构造函数：

```rust
fn pass_by_name(name: &str) -> Option<Box<dyn Pass>> {
    match name {
        "count-ops" => Some(Box::new(CountOps)),
        "myisa-select" => Some(Box::new(MySelect::new())),
        _ => None,
    }
}
```
