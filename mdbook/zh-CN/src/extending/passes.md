# pass 与 pass 集合

pass 是实现 `mlirpass::Pass` 的类型，对 op 集合 `O` 和执行器 `X` 泛型；约束写明它需要什么。

```rust
use mlircontext::{Contains, Error, OpId, SSA};
use mlirpass::{Options, Pass};
use moremath::Executor;

/// `xuantie-select`：把 arith 的模式选成玄铁指令
pub struct XuantieSelect;

impl<'a, O, X> Pass<'a, O, X> for XuantieSelect
where
    O: mlirformat::Registry<'a> + Contains<Mula<'a>> + Contains<arith::Addi<'a>> + Contains<arith::Muli<'a>>,
    X: Executor + Sync,
{
    const NAME: &'static str = "xuantie-select";
    const ANCHOR: Option<&'static str> = Some("func.func");
    const OPTIONS: &'static [&'static str] = &["mac", "condmov"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, o: &Options<'_>, _: &X) -> Result<(), Error> {
        let mac = o.flag("mac", true)?;
        // 建 pattern 集合的 Selection，在 `op` 上 apply_greedily
        Ok(())
    }
}
```

- `NAME` 是 `--pass-pipeline` 里写的名字；`OPTIONS` 是它接受的选项（`xuantie-select{mac=false}`）。
- `ANCHOR` 是它运行的 op；锚定在 isolated op 上的 pass 可以按函数并行。
- 用 `ssa.get::<T>(op)` 读带类型的 op；用生成的访问器读分组（`Mula::acc(&ssa, op)`）。

## pass 集合

```rust
type Mine = (XuantieSelect, (XuantieLegalize, ()));
type All = mlirpass::BothPasses<mlirpass::Transforms, Mine>;

mlirpass::check_unique::<Ops, X, All>()?;   // 整个集合里名字唯一
let pm = mlirpass::parse::<Ops, X, All, mlirpass::NoVerify>(
    "builtin.module(func.func(canonicalize,xuantie-select,cse))")?;
pm.run(&mut ssa, module, &x)?;
```

集合是类型列表，怎样嵌套、怎样排列都不改变结果。上游的方言专用 pass 也一样，写出它们的类型就加进来了。

## 每个 pass 之后的校验

`parse` / `PassManager` 的第四个参数是每个 pass 之后运行的检查（`trait Verify`）：`NoVerify`，或者你自己调用
`mlirformat::verify` 的类型。

## 并行的 pass

锚定在 isolated op 上的 pass 可以按函数工作：`SSA::lend` 把 op 拆到它自己的 `SSA`，在 `x` 上的任务修改它，`unlend`
放回去，所有 id 不变。输出必须与串行的逐字节相同——`ThreadSingle` 和 `ThreadMulti` 都要测。
