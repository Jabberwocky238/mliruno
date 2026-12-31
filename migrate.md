# mlirpass 框架改造：交接文档

写于 2026-12-30，基于本地 master `8e51a6769`（未推送）。下文的行号和计数都以它为准，动手前请重新核对。

**状态：方案已和用户逐点讨论，代码一行未动。** 全部落地后可以删掉本文件，长期有效的结论写进 `SPEC.md`。

## 1. 要做成什么样

这几处改动互相依赖，是同一件事：

| 改动 | 现在 | 改后 | 用户意见 |
|---|---|---|---|
| 改 IR 的途径 | 四种：`Rewriter`、`Build`、`dialects.create_op`、直接 `ssa.xxx_mut()` | 只有 `Rewriter` | 已认可 |
| `PassCx` | `ctx` + `dialects`，每个 pass 都带着 | 删掉 | 已认可 |
| 行为表 | 约 19 张按 op 名查的表，每个 pass 自己建、自己存 | 一张 `Behaviors`，整条流水线共用 | 用户要求写入本文交接 |
| 分层 | `behaviors` 有 25 个文件反过来引用 `passes` | `src/*.rs` ← `behaviors` ← `analysis` ← `passes`，没有反向引用 | 用户定：底层直接平铺在 `src/`，不建 `ir/` |
| 分析结果 | 每个 pass 自己算、用完就扔 | 每个函数一份 `Analyses` 缓存，跨 pass 复用，按版本号判断失效 | 已认可 |

框架层面最后只有两张表：

- **`Behaviors`**：op 是什么样的。整条流水线一份，所有 pass 借用。
- **`RuleTable`**：这次要把 op 改成什么。每个用规则的 pass 自带一份。

`mlirformat` 的 `Dialects`（op 编号、打印、校验、访存事实）不属于 mlirpass 框架，保持原样。

目标签名：

```rust
pub trait Pass<E: Executor + Sync>: Send + Sync {
    fn run(&self, exec: &E, rw: &mut Rewriter<'_, '_, Shared<'_>>, op: OpId) -> Result<(), PassError>;
}

// src/rewriter.rs：最底层，不知道有行为表
pub struct Rewriter<'s, 'a, L> {
    ssa: &'s mut StaticSingleAssignment<'a>,
    ctx: &'s Context,           // 见 3.2 的“借用”
    dialects: &'s Dialects,
    edits: &'s Cell<u64>,       // 内容版本，每次改动加一，见 3.5
    listen: L,
}

// analysis/：pass 拿到的 L。能查行为和分析，不记日志
pub struct Shared<'s> { behaviors: &'s Behaviors, analyses: &'s Analyses }
// behaviors/：规则拿到的 L。能查行为，也记日志
pub struct Tracked<'s> { behaviors: &'s Behaviors, log: Vec<Change>, /* 驱动专用的字段 */ }
```

## 2. 为什么改

### 2.1 `Rewriter` 被绕开
它把改 IR、行为表、改动日志绑在一起，自写算法只需要第一件：

- `Rewriter::new` 要 `&Behaviors`，不用行为表的 pass 也得先建一份。
- 日志每次都写进 `Vec`，但只有规则驱动等少数几处读。`canonicalize.rs` 自己有 3 处写明“不经 Rewriter、不分配”。
- 缺操作：换后继、替换部分使用、在中间插块参数、挪块等都没有。

结果：137 个文件约 1000 处直接改 `ssa`；又造了 `Build`（约 170 处 `Build::new`），与 `Rewriter` 重复，还多出 `IrBuild` trait（`consts.rs`）兼容两边。

### 2.2 `PassCx` 多余
`ssa.ctx()` 已经能拿到 `Context`，传两份还可能不一致（`Rewriter::new` 里有个 `assert!` 专门防这个）。

### 2.3 行为表每个 pass 各存一份
- 非测试代码里有 68 处 `Behaviors::upstream()`，另有几十处单张表的 `upstream()`。
- 有的在循环里建：`passes/dialects/llvm/loop_rotate.rs:781`、`passes/reify.rs:179`。
- 只有 5 个 pass 开放 `behaviors_mut`，其余的外部方言登记不进去。`docc` 现在要给 LICM、规范化、SCCP 逐个登记。
- 每次查表都对 op 全名做哈希。op 有整数编号（`Operation::kind()`），但编号由 `Dialects` 给，pass 建表时手里没有它。

## 3. 设计

### 3.1 `Behaviors`：一张表，行是 op，列是行为

```rust
pub struct Behaviors {
    index: Vec<u32>,            // op 编号 → 行号；没登记行为的 op 没有行
    rows: Vec<OpBehaviors>,
    constants: /* 方言 → 常量怎么物化，按登记次序试 */,
}

struct OpBehaviors {
    fold: Option<Box<dyn FoldHandler>>,
    branch: Option<Box<dyn BranchHandler>>,
    // ……
}

b.op::<arith::AddI>().fold().int_range().combine();
b.op::<X>().fold_with(|x, ssa, consts| ..);   // 对应现在各表的 `on(闭包)`
```

用 `index` + `rows` 两层，是因为机器方言的 op 很多，给每个编号都留一整行会浪费内存。

**并进来的列**（现在的表 → 列）：

- `FoldTable.folds`、`BranchTable`、`CombineTable`、`SpeculateTable`、`IntRangeTable`、`WidenTable`、`BufferizeTable`、`PartitionTable`：各一列
- `RegionBranchTable`：两列（带 region 的 op、终结符）
- `PromoteTable`：三列（分配、读写、region）
- `GeneralizeTable`（现在在 `passes/transforms/linalg_generalize.rs`，trait 要一起挪到 `behaviors`）
- 机器层：`BitsTable`、`Roles`（跟着架构特性开关）

**不并进来的：**

| 现在 | 去处 |
|---|---|
| `RuleTable` | 留在 pass |
| `InlineTable` | 三个方言名 / op 名集合，是内联 pass 的配置，留在 pass；名字可以不再叫 Table |
| `IntRangeTable.edges`、`BitsTable.narrow_multi` | 开关，改成用到它的 pass 或分析的选项。`docc` 用了 `narrow_edges()` |
| `IntRangeTable.widths`、`BitsTable.narrow` | 用户定：留在机器层，见表后说明 |
| `sched.rs` 的 `Model` | 已核对：每个目标一张，和发射宽度、寄存器压力放在一起，宿主可以改登记。是调度 pass 的机器参数，留在那里 |
| `Table<dyn SymbolOp>` | 在 `mlirformat`，本次不动 |

**类型的位宽留在机器层**（用户 2026-12-30 定）：

- `calvx.ptr` 按 32 位推导、写 `aarch64.w` / `x86.r32` 会清高 32 位，都由目标自己给出，作为参数交给用到它的分析或 pass。
- 不进 `Behaviors`，也不在 `mlircontext` 的 `TypeTrait` 上加方法。
- 登记时按类型（`T: TypeTrait`），不按类型名字符串。
- “写入清高位”是指令集的规定，不能从宽度推出来：x86 写 `r32` 清高位，写 `r16` 不清。两种事实分开给。

**注意：**

- 编号来自某一个 `Dialects`，所以 `Behaviors` 要按它来建，也只能配它用；用错时要报错，不能悄悄查到别的 op。
- 没有编号的 op 一律答“不知道”。`mem2reg`、`sroa`、向量化新建的 op 因此都要补上编号，产物会有一次变化（常量次序、寄存器），用户 2026-12-30 同意，以补编号之后的产物为新基线。以前按名字查得到、现在没编号的情况要逐个看：`Dialects::stamp_kinds` 可以补编号。
- 登记的 op 不在这个 `Dialects` 里时，跳过该行即可（IR 里不会有它的编号）。
- 非测试代码里没有发现删减或定制过的表，都是完整的 `upstream()`，所以共用后产物应当不变。`docc` 的定制在它自己仓库里。
- 列是固定的字段，静态类型，不要用 `Any` 向下转型，也不要按字符串分派。

### 3.2 `Rewriter<L>`

- **`L`**：实现一个小 trait（在 `src/rewriter.rs`），回调“新建 / 改动 / 删除”，对应现在的 `Change`。`Shared` 的实现为空，编译后没有开销。注意有些方法为了记日志会先收集使用者列表，这类收集也只能在 `L` 要记时做。
- **为什么 `Rewriter` 不直接带 `behaviors` 字段**：折叠、分支、栈槽提升、加宽、缓冲化、分片、机器 op 这些行为自己就要改 IR，方法里要用 `Rewriter`。`Rewriter` 再依赖 `Behaviors` 就成环了。现在 `Rewriter` 自己的方法里只有 `set_branch_operands` 用到分支表，把它移到 `behaviors/`。
- **`rw.behaviors()` 写法不变**，定义在 `behaviors/` 里：`Shared` 和 `Tracked` 两种 `L` 都有（`behaviors/` 里放一个小 trait，`analysis/` 为 `Shared` 实现它），返回的引用不占着 `rw`。
- **`L` 不设默认参数**：默认成 `Tracked` 会让底层引用上层。在 `behaviors/` 里给规则用的那一种起个类型别名，`Rule::rewrite` 等签名用脚本统一替换。
- **从 pass 到规则**：规则驱动从 pass 拿到的 `Rewriter` 借出一个带日志的，例如 `rw.tracked()`，同样定义在 `behaviors/`。
- **驱动专用的字段**（`branch_map`、`dom_memo`、`trace`）跟着 `Tracked` 走。
- **`old_casts`**：`Rewriter` 和 `Build` 都有，只有方言转换用。建议作为参数交给 `Cast`，不留在 `Rewriter` 上。
- **借用（最容易踩的坑）**：现在 `rw.ctx()` 返回 `&'s Context`，不占着 `rw`，大量规则先取 `ctx` 再改 IR。若改成从 `ssa.ctx()` 取，会占着 `ssa`，几千处编译不过。所以字段 `ctx: &'s Context` 要保留，由最外层（`PassManager::run`、借出子 IR 处）`ssa.ctx().clone()` 一次再借进来。`Context` 内部是 `Arc`，clone 很便宜。
- **`Build` 独有、要搬过来的**：`op_with_props`、`cast_to`、`retype_arg`、`split_at`；`move_region_before` 与 `inline_region_before` 是同一件事，留一个。
- **补齐的操作**，按现在直接调用的次数：

  | 次数 | 操作 |
  |---|---|
  | 40 以上 | `op.erase` 282、`value.replace_all_uses` 124、`block.add_arg` 68、`op.update` 66、`op.set_operand` 62、`op.replace` 52、`op.insert` 49、`region.add_block` 47 |
  | 20 到 40 | `op.clone_op` 38、`op.edit` 31、`op.move_to` 31、`value.set_ty` 26、`block.erase_arg` 26、`op.set_successor` 20 |
  | 20 以下 | `region.splice` 18、`region.insert_block` 18、`op.split_block` 16、`value.replace_uses_if` 15、`block.move_to` 10、`block.erase` 9、`block.splice` 7、`block.insert_arg` 6、`op.detach` 6、`region.erase` 4 |

- **不要留 `ssa_mut()` 这类后门**，否则又会被绕开。缺什么操作就补什么。

### 3.3 流水线入口
`PassManager::run` 接收执行器、`&Dialects`、`&Behaviors` 和 `ssa`，由它建 `Rewriter<Shared>` 传给各 pass。`manager.rs` 的 `run_each` 把函数借出成子 IR 时，在每个任务里为子 IR 建一个。`run_top` 的签名同步改。

### 3.4 分层

```
src/*.rs ← behaviors ← analysis ← passes
```

**底层直接平铺在 `src/`，不建 `ir/` 文件夹**（用户 2026-12-30 定）。

| 去处 | 内容 |
|---|---|
| `src/rewriter.rs`（新） | 从 `behaviors/rewrite/mod.rs` 拆出 `Rewriter`、`Change` 和 `L` 的 trait |
| `src/consts.rs`（已有） | 加上 `passes/conversions/llvm_lower.rs` 的 `normalize`、`case_values`、`case_values_wide` |
| `src/layout/` | 删掉（用户 2026-12-30）：大小、对齐、偏移做成 mlirformat 里类型和 `GEPOp` 自己的方法；`LlvmTy` 并进 `behaviors/select/`；`PtrWidth` / `P32` / `P64` 留在 `src/ptr_width.rs` |
| `behaviors/` | 从 `passes` 搬来 `affine_apply/`（含 `Ofr`）、`memref_view/`、`reify.rs`，以及 `linalg_generalize.rs` 里的 `GeneralizeTable` / `NamedOps` / `upstream_named`；从 `analysis` 搬来 `affine_validity` |

- `Rule`、`RuleTable`、各条规则和 `select/` 留在 `behaviors/`，不整体搬动。
- `AffineValidity` 要跟着搬，是因为 `ComposedApply` 用 `MapComposer`，`MapComposer` 又用它；它自己只依赖 `Behaviors`。
- 用脚本按名字模拟过相近的分法（`Ofr` 和 `memref_view` 的一部分放在底层），反向引用为 0。这里改放 `behaviors/`，它们只被 `behaviors` 和 `passes` 使用，不会产生反向引用。脚本只认名字，以编译结果为准。
- 同一个 crate 里编译器不管模块先后，要加一条测试：扫描各层源码的 `use` 和路径，出现反向引用就失败，带正例和反例。`src/pass.rs`、`src/lib.rs` 是对外接口，不算底层，不受此限。

### 3.5 `Analyses`：分析结果跨 pass 复用

**现状**（regex-lite，release，aarch64，采样）：分析占 mlirpass 约 25% 的时间，前几名是别名 5.3%、取值范围 4.1%、循环 3.3%、活跃值 2.9%、调用图 2.7%。20 个 op 以上的函数里，55% 的 pass 运行没有改动 IR。`Cfg::new` 在 13 个 pass 文件里有 33 处。25% 是能省的上限，实际会明显少。

**缓存跟着函数走。** `manager.rs` 的 `Group` 把相邻的按函数 pass 合成一组，在一个任务里依次跑；`Analyses` 建在这里，组跑完就丢。不跨线程，不加锁。

```rust
let cfg   = rw.analyses().cfg(region);     // 有效就给，失效才重算
let loops = rw.analyses().loops(region);   // 内部也用上面那份 cfg
```

**按版本号判断失效，不让 pass 声明“保留了哪些分析”**（漏写就是错误编译）：

| 分析依赖什么 | 例子 | 版本 |
|---|---|---|
| 只看控制流 | `Cfg`（含支配树）、循环、块顺序、强连通分量 | `ssa.cfg().version()`，已有 |
| 还看 op 内容 | 别名、取值范围、活跃值、循环访存、约束 | 内容版本 `edits`，新加；控制流版本也要一起比 |
| 跨函数 | 调用图、符号、参数捕获 | 不进缓存，仍由模块级 pass 自己算 |

归类时看实现真正读了什么，拿不准的一律算“看内容”。

- **内容版本由 `Rewriter` 加一**，不动 `mlircontext`。所以这一类必须等所有改 IR 的地方都换成 `Rewriter` 之后才能缓存，否则有人绕过去，缓存就是错的。`tracked()` 借出的那个共用同一个计数。
- **量过的结果（2026-12-30）**：控制流图与循环的缓存让用到它们的几个 pass 快 10%–11%，留下。别名七成是重复计算，但缓存后没有变快，
  按规矩不留；取值范围、活跃值各只有一个 pass 用一次。所以“看内容”的一类与内容版本 `edits` 都没有加。
- **借出子 IR**：子 IR 有自己的计数和缓存；归还后，外层的内容版本要加一。
- **pass 把函数换成新 op**（选指令把 `llvm.func` 换成 `func.func`）：缓存的键是 region，换了 region 自然不命中；要确认旧编号不会被重用成别的 region。
- **交出 `Rc`**：pass 拿着旧结果继续改 IR，语义和现在“开头算一次”相同。
- **带选项的分析**（如 `IntRanges` 的边上收紧、位宽）：选项算进键里。
- **每种分析一个固定字段**，不用 `Any`，不按名字查。
- **调试构建命中时重算一遍比对**，不一致就 panic。`DomMemo` 已经这么做，它连同 `DomFacts` 以后并进这里；但规则也在用它，而规则在 `behaviors`、不能引用 `analysis`，所以并之前先想好从哪里递进去，不行就保留。

## 4. 落地步骤

每一步单独可编译、可验证、单独提交。

1. **小修（与大改无关，可先做）**：`loop_rotate.rs:781`、`reify.rs:179` 不在循环里建表。`loop_unswitch.rs:291`、`:384`，`slp_vectorize.rs:728`，`switch_table.rs:271` 在函数里临时建表，看调用频率一并处理。
2. **`Behaviors` 合成一张表，流水线共用。** 先借用现成的 `PassCx` 传 `&Behaviors`，各 pass 删掉自己的表。这样不用等签名改完。
   - 顺手清掉分析里自己建表的地方：`analysis/int_ranges/mod.rs:31`、`int_range_opts.rs:31`。
   - 5 个 `behaviors_mut` 和 `promote_mut`、`widen_mut`、`int_range_mut` 等入口随之消失，改为在流水线那一份上登记。
3. **`Rewriter<L>`**：拆到 `src/rewriter.rs`，加 `L`，补齐操作，删 `Build`、`IrBuild`。然后按 3.4 搬文件、加分层测试（搬家单独一个提交）。
4. **按目录分批**把 `ssa.xxx_mut()`、`dialects.create_op` 换成 `Rewriter`：`passes/conversions`（约 240 处）、`passes/dialects`（约 400 处）、`passes/transforms`（约 340 处）、`behaviors`（约 30 处）。
5. **改 `Pass::run` 签名，删 `PassCx`。** 这一步之后 pass 拿不到可变的 `ssa`，编译器会替你找出漏网的。
6. **`Analyses`**：先做只看控制流的一类（版本号现成，第 2 步之后随时可以提前做，先借 `PassCx` 传），第 5 步完成后再做看内容的一类。每加一种单独测编译速度，没变快的不留。
7. **改 `SPEC.md`**：7.3 节“缓存由用它的 pass 持有”改为 3.5 的做法（`crates/mlirpass/README.md`、`README.zh-CN.md` 同改）；第 595 行“行为表的归属只有两种”改为“op 的事实在 `Behaviors`，规则归 pass”；同段“注册表”“`Rewriter`”的说明、第 7 节目录说明、第 614 行的依赖方向一起更新。`behaviors/mod.rs` 开头的模块说明也写着“由 pass 自己保存”，同改。

**做完的标志**（非测试代码）：

- `grep` 不到 `PassCx`、`struct Build`、`IrBuild`
- `passes/` 里没有 `ssa.(op|value|block|region)_mut(`，也没有 `dialects.create_op`
- `Behaviors::upstream` 只在流水线入口和测试里出现
- `behaviors/` 里没有 `XxxTable`，只剩 `RuleTable`
- `passes/` 里没有 `Cfg::new`，都从 `rw.analyses()` 取
- 分层测试通过：`behaviors/` 不引用 `analysis`、`passes`，`analysis/` 不引用 `passes`，`src/rewriter.rs`、`src/consts.rs` 不引用这三层

## 5. 验证

产物必须逐字节不变（第 2 步补编号那一次除外，见 3.1）。每一步都做：

- **测试**：`cargo test -p mlirpass -p mliruno -p mlirtarget -p mlirformat --all-features --lib --bins --tests`。`8e51a6769` 是 2899 过、0 败。不跑 mlirformat 文档测试。
- **单特性 check**：`dialect-aarch64`、`dialect-x86`、`dialect-riscv`、全关，各跑 `mlirformat`、`mlirpass`、`mlirtarget`。
- **`uno-opt` 用例对比**：同一批输入，改前改后的输出和退出码比对（上次 10022 个，0 不同）。
- **目标文件对比**：用 `exts/rustc_codegen_mliruno` 的后端编三个架构、`-O0` / `-O3`，逐字节比；再开 `MLIRUNO_UNWIND=1`、`-Cpanic=unwind` 比一遍，否则走不到 invoke / landing pad。
- **编译速度**：后端编 regex-lite（`-O3`）基线约 0.71 秒。第 2 步应该变快或持平，第 3、4 步不能变慢。
- **新增测试要有正例和反例**：例如外部方言只登记一次、多个 pass 都能看到；配错 `Dialects` 时报错；记日志与不记日志的 `Rewriter` 改出的 IR 相同。

上一轮用的脚本在 `/private/tmp/claude-502/s/033483328207/scratchpad/`：`v5.sh`（四路一起跑）、`arch.sh`、`cmp.js`、`objs.sh`、`objsw.sh`、`objdiff.sh`；基线是 `base3.json`、`base2/uno-opt`、`base2/backend-sc4.dylib`。那是临时目录，重启会清空；没了就按上面的说明重写，基线从 `8e51a6769` 编。脚本里引用了别的会话的编译目录，换成自己的。

## 6. 未定事项

没有。落地中遇到与本文冲突、要改设计的地方，先问用户。

## 7. 下游

`docc`（约 34 个文件用到 `PassCx`，另有行为登记）、`j8`、`jellygas` 各 1 个文件。它们升级到新版 mliruno 时再改，这次不动。仓库内的 `exts/`、`src/main/uno-opt.rs`、`tests/` 要一起改。

## 8. 顺带发现，未修，不在本次范围

- `memref.subview` 的动态大小个数与静态数组对不上时，校验器没拦住，`canonicalize` 会崩。应在 `mlirformat` 的 `SubViewOp` 校验里报错。
- `passes/conversions/memref_to_llvm.rs` 的 `one` 有 634 行，逐个试 op 类型，还用 `starts_with("memref.")` 判断，应拆成规则。
- `MachineOp` 有 185 份实现，很多只写一句 `plain_operands() -> true`；做 `Roles` 那一列时可以顺便改成登记时给出。
- `behaviors/select/intr.rs` 开头关于 `ctpop` 的说明已过时：aarch64 的专用规则在 `llvm_to_aarch64/intr.rs`；x86 没看到用 `popcnt`。

## 9. 干活的规矩

- 直接在 `~/mliruno` 改，不建 worktree、不复制仓库。可能有别的会话同时在改，动 `behaviors/` 前先打招呼。
- 不用全局变量，尽量不用 `'static`；禁 `pub mod`；可见性取最小；不扩展过程宏，`macro_rules!` 里不套属性宏；不加锁。
- 执行器写成泛型，放第一个参数。
- 不跑 `cargo fmt`，不手传 `RUSTFLAGS`；脚本只用 bash 或 js。
- 测完直接提交本地 master，只提交自己的路径，不 `--amend`；不推送、不发版。
