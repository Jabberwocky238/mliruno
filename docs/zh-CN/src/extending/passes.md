# 编写 pass

pass 是实现了 `Pass` 的结构体。它在一个 op（及其内部）上运行，并且可能被不同线程**同时**在多个 op 上调用——
所以要 `Send + Sync`，方法收 `&self`。

```rust
use functable::Executor;
use mliruno::context::OpId;
use mliruno::pass::{Pass, PassError, PassRewriter};

pub struct CountOps;

impl<E: Executor + Sync> Pass<E> for CountOps {
    fn name(&self) -> &str { "count-ops" }

    fn anchor(&self) -> Option<&str> { Some("func.func") }   // None：任意 op

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, op: OpId) -> Result<(), PassError> {
        let n = rw.ssa().op(op).preorder().count();
        println!("{n} ops");
        Ok(())
    }
}
```

报错时指向出问题的 op：`Err(PassError::new(Pass::<E>::name(self), "原因").at(op))`，`uno-opt` 会写成 `文件:行:列: error: ..`。

如果 pass 每次只改一个函数、从不看别的函数，就让 `per_function` 返回 `true`：管理器会把它和相邻的同类 pass 成组，每个函数只借出一次。

## 接进流水线

```rust
let pm = PassManager::on("func.func")
    .add(Canonicalize::new())
    .add(CountOps)
    .add(MySelect::new());
let behaviors = Behaviors::upstream(&dialects);   // 各 pass 共用
pm.run(&exec, &dialects, &behaviors, &mut ssa)?;
```

`PassManager` 也是 `Pass`；用 `nest(anchor, inner)` 组嵌套流水线。管理器把每个锚定的 op 借出、并行地在它们上面跑流水线，
所以你的 pass 每次调用看到的是一个隔离的 op，不需要任何同步。

## pass 内部的并行

`exec` 让 pass 拆分自己的工作。`scope` 的用法同 `std::thread::scope`：闭包里加的任务可以借用调用方的东西，
`scope` 返回时全部完成。空闲线程领走任务；任务里还可以再 `scope`（嵌套并行）。

```rust
let mut parts: Vec<_> = /* 互相独立的部分，例如借出的子 op */;
exec.scope(|s| {
    for p in parts.iter_mut() {
        s.execute(move || work(p), None);
    }
});
```

用 `StaticSingleAssignment::lend` / `unlend`（隔离的 op）或 `fork` / `absorb`（新建的 IR）给每个任务一个自己的 `ControlFlowGraph`。不要引入锁。

## pass 的状态与选项

- 配置放在结构体里，运行前设好（builder 风格：`Canonicalize::new().region_simplify(RegionSimplify::Aggressive)`）。
- pass 用到的行为表是结构体字段，经 `*_mut()` 访问器暴露，让使用者登记更多 op（见[行为](behaviors.md)）。
- 不同 op 上的运行之间不共享任何可变状态。每次运行的临时数据放在 `run` 的栈上。

## 修改 IR

- 类型化访问：`ssa.op(op).get::<T>()`、`ssa.op(op).is::<T>()`；只问是哪个 op 时用 `is`。
- 写回：`ssa.op_mut(op).update(&t)`（同一 op）或 `.rewrite(&t, kind)`（A → B）。
- 新建：`cx.dialects().create_op(ssa, &t, At::..)`。
- 块与 region：`ssa.block(b).ops()`、`.args()`、`.preds()`，`ssa.region(r).blocks()`，`ssa.region_mut(r).add_block()`。
- 使用：`ssa.value(v).uses()`、`ssa.value_mut(v).replace_all_uses(new)`。
- 模式式的变换，优先写成登记进 `Canonicalize` 的 `Rule`，或在 `Rewriter` 之上写自己的驱动。

## 方言转换

转换（`arith_to_llvm`、`scf_to_cf`、`llvm_to_riscv`……）也是 pass。mliruno 的惯例是每对 源 → 目标 一个文件，放在
`passes/conversions/`，命名为 `<Src>To<Dst>`（如 `ArithToLlvm`）。转换先折叠源 op，再经结构体把每个 op 改写成目标 op。
内置目标的选指令共用一个驱动，每个源 op 只描述一次（`behaviors/select/`）；这一层是内部的，外置 ISA 的选指令按普通转换来写。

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
