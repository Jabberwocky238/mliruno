# 自己的驱动程序

`mliruno` 二进制运行在 mliruno 的注册表和 pass 集合上，在它编译时就定了。所以扩展要发布**自己的驱动程序**：一个用
自己的注册表解析、跑自己的 pass 集合、写出结果的 `main`。只有几十行。

```rust
use moremath::{Executor, ThreadMulti};

type All = mlirpass::BothPasses<mlirpass::Transforms, Mine>;

fn compile(src: &str, pipeline: &str, threads: usize) -> Result<String, Box<dyn std::error::Error>> {
    let pool = ThreadMulti::from(threads);                   // 所有工作共用一个池
    let (mut ssa, aliases) = mlirformat::parse::<Ops>(src)?;
    mlirformat::verify(&ssa)?;
    let pm = mlirpass::parse::<Ops, ThreadMulti, All, mlirpass::NoVerify>(pipeline)?;
    let module = ssa.block_ops(ssa.top()).next().ok_or("empty input")?; // 顶层的 builtin.module
    pm.run(&mut ssa, module, &pool)?;
    Ok(mlirformat::print(&ssa, &aliases, false)?)
}
```

值得沿用上游工具的约定：

- 适用的地方接受 `mlir-opt` 的参数（`--pass-pipeline`、`-o`、`-`、`--mlir-disable-threading`），为 `mlir-opt` 写的脚本和
  测试可以照用。
- 解析、pass、打印共用一个执行器；`--mlir-disable-threading` 就是 `ThreadMulti::from(1)`。
- 出错时以状态 1 退出并给出信息，绝不 panic。

前端——[案例](riscvc.md)里是 C——也是你的：直接建 `SSA<Ops>`（`ssa.create(..)` 配 `X::state(XParts { .. }, ..)`），
或者打印出 MLIR 文本交给 `parse`。
