# mliruno uno-opt 基准测试

[English](BENCHMARK.md) | 中文

`uno-opt`（`src/main/uno-opt.rs`）对标 `mlir-opt`：读入 IR 文字，跑 pass，再打印。

本文分两部分，先看编译结果，再看编译速度：

1. **编译结果的质量**：同一输入、同一 pass，`uno-opt` 的输出要和 `mlir-opt` 等价，不能为了快而少做优化。
2. **编译速度**：`uno-opt` 自己跑多快、占多少内存。

测于 2026-12-06，代码版本 `a1b64fbb`。

## 环境

| 项目 | 值 |
|---|---|
| 机器 | Apple M5 Max，18 核（6 性能核 + 12 能效核），128 GiB 内存 |
| 系统 | macOS 26.6 |
| uno-opt | `cargo build --profile dist --bin uno-opt`（release + fat LTO + `codegen-units = 1`） |
| mlir-opt | LLVM 23.1.5，Optimized build（`~/llvm-project/build-mlir/bin/mlir-opt`） |
| 多线程 / 单线程 | 两边都用缺省（多线程）和 `--mlir-disable-threading`（单线程） |

**负载说明**：测量时同一台机器上还有其他会话在编译，负载平均值在 7–14 之间。
- 墙钟时间每组跑 5 次取最好值，但仍有个别离群值（见下文标注）。
- 退役指令数（`/usr/bin/time -l` 的 `instructions retired`）不受负载影响，作为稳定的对照一并给出。

## 输入

`scripts/bench/gen.py` 生成，内容是 `func` + `arith` + `scf` + `memref`。故意放了很多冗余，让 canonicalize 和 cse 有活干：
- 重复常量；
- `x + 0`、`x * 1`；
- 相同的表达式。

| 规模 | 函数 × 每函数算术 op | 大小 |
|---|---|---|
| 200x50 | 200 × 50 | 0.5 MiB |
| 2000x50 | 2000 × 50 | 5.4 MiB |
| 10000x80 | 10000 × 80 | 41.0 MiB |

pass 组合：

| 名字 | 命令行 |
|---|---|
| parse+print | 只读入再打印 |
| canonicalize | `--canonicalize` |
| cse | `--cse` |
| canon,cse | `--canonicalize --cse` |
| f(canon) | `--pass-pipeline=builtin.module(func.func(canonicalize))` |
| f(cse) | `--pass-pipeline=builtin.module(func.func(cse))` |
| f(canon,cse) | `--pass-pipeline=builtin.module(func.func(canonicalize,cse))` |

---

## 一、编译结果的质量

### 1. bench 输入：21 / 21 逐字一致

三种规模 × 七种 pass 组合，`uno-opt` 的输出和 `mlir-opt` **逐字一致**（只忽略空行）。剩下的 op 数也完全相同，例如 10000x80：

| pass | uno-opt 剩下的 op | mlir-opt 剩下的 op |
|---|---|---|
| parse+print | 1,138,572 | 1,138,572 |
| canonicalize | 180,938 | 180,938 |
| cse | 797,382 | 797,382 |
| canon,cse | 180,224 | 180,224 |
| f(canon) | 180,938 | 180,938 |
| f(cse) | 797,382 | 797,382 |
| f(canon,cse) | 180,224 | 180,224 |

所以下面"二、编译速度"里的对比，两边做的是同样多的工作。

测这一项时发现并修了一个质量缺口：CSE 原来不把操作数顺序不同的可交换 op（如 `xori a, b` 与 `xori b, a`）当成相同，2000x50 上 canonicalize+cse 比 mlir-opt 多剩 95 个 op。修正后与 MLIR 的 `OperationEquivalence` 一致（`fab47d75`）。

复现：`python3 scripts/bench/quality.py <uno-opt> 200x50,2000x50,10000x80`

### 2. 全部 fixture：还有差距

fixture 取自 MLIR 上游测试，共 2357 个文件，在 `crates/mlirformat/tests/fixtures/custom/`。逐个文件用 `--split-input-file` 对比两边的输出：

| 模式 | 逐字一致 | 不一致：op 数相同 | 不一致：uno-opt 剩下的更多 | 不一致：uno-opt 剩下的更少 | uno-opt 读不进 |
|---|---|---|---|---|---|
| 只读入再打印 | **1334** | 2 | — | — | 1021 |
| canonicalize | **1023** | 50 | 243 | 20 | 1021 |
| cse | **1224** | 4 | 108 | — | 1021 |

- "uno-opt 读不进"：文件用到了还不支持的方言（spirv、omp、acc 等），或者某些 op 的格式还没做，所以这些文件不参与比较。
- "uno-opt 剩下的更多"：`uno-opt` 少做了优化，这是要补的缺口。
  - canonicalize 的缺口主要在 vector（缺规则最多）、affine、memref、tosa、linalg 的规范化规则，正在逐个方言补。
  - cse 的 108 个是 CSE 自身的缺口，待查。
- 这些缺口只出现在 bench 输入没有用到的方言上。bench 用到的 func / arith / scf / memref 子集上，结果与 mlir-opt 相同（见上一节）。

复现：`python3 scripts/bench/fixture_quality.py <uno-opt>`

---

## 二、编译速度

墙钟时间取 5 次中最好的一次；内存是峰值 RSS。"倍数"是 mlir-opt 多线程耗时 ÷ uno-opt 多线程耗时。

### 10000x80（41.0 MiB）

| pass | uno-opt 多线程 | uno-opt 单线程 | mlir-opt 多线程 | mlir-opt 单线程 | 倍数 |
|---|---|---|---|---|---|
| parse+print | **0.151s** / 895 MiB | 1.329s / 1284 MiB | 1.538s / 431 MiB | 1.711s / 462 MiB | 10.2x |
| canonicalize | **0.304s** / 830 MiB | 2.002s / 1121 MiB | 1.741s / 444 MiB | 5.510s¹ / 478 MiB | 5.7x |
| cse | **0.589s**¹ / 860 MiB | 3.770s¹ / 1206 MiB | 4.345s¹ / 416 MiB | 4.515s¹ / 445 MiB | 7.4x |
| canon,cse | **0.857s**¹ / 883 MiB | 2.644s / 1126 MiB | 1.975s / 448 MiB | 1.924s / 479 MiB | 2.3x |
| f(canon) | **0.315s** / 830 MiB | 1.579s / 1078 MiB | 1.102s / 393 MiB | 1.490s / 423 MiB | 3.5x |
| f(cse) | **0.272s** / 862 MiB | 1.191s / 1203 MiB | 1.319s / 425 MiB | 1.668s / 458 MiB | 4.9x |
| f(canon,cse) | **0.301s** / 826 MiB | 1.600s / 1078 MiB | 1.093s / 402 MiB | 1.487s / 437 MiB | 3.6x |

¹ 受机器负载干扰的离群值。作为参考，同一天早些时候负载较低的一轮（uno-opt 为当天 11:58 的 dist 构建，比本轮早几个提交）测得：
- uno-opt 多线程：cse 0.255s，canon,cse 0.373s；
- mlir-opt：多线程 cse 1.259s，单线程 canonicalize 1.494s、cse 1.399s。

### 2000x50（5.4 MiB）

| pass | uno-opt 多线程 | uno-opt 单线程 | mlir-opt 多线程 | mlir-opt 单线程 | 倍数 |
|---|---|---|---|---|---|
| parse+print | **0.031s** / 141 MiB | 0.164s / 173 MiB | 0.185s / 77 MiB | 0.206s / 80 MiB | 5.9x |
| canonicalize | **0.059s** / 193 MiB | 0.278s / 154 MiB | 0.239s / 85 MiB | 0.269s / 91 MiB | 4.0x |
| cse | **0.053s** / 192 MiB | 0.158s / 161 MiB | 0.198s / 77 MiB | 0.214s / 81 MiB | 3.7x |
| canon,cse | **0.075s** / 224 MiB | 0.300s / 156 MiB | 0.270s / 90 MiB | 0.268s / 91 MiB | 3.6x |
| f(canon) | **0.063s** / 193 MiB | 0.262s / 156 MiB | 0.193s / 77 MiB | 0.249s / 80 MiB | 3.1x |
| f(cse) | **0.061s** / 195 MiB | 0.198s / 164 MiB | 0.221s / 82 MiB | 0.234s / 85 MiB | 3.6x |
| f(canon,cse) | **0.066s** / 192 MiB | 0.291s / 156 MiB | 0.175s / 81 MiB | 0.220s / 81 MiB | 2.6x |

### 200x50（0.5 MiB）

| pass | uno-opt 多线程 | uno-opt 单线程 | mlir-opt 多线程 | mlir-opt 单线程 | 倍数 |
|---|---|---|---|---|---|
| parse+print | **0.015s** | 0.022s | 0.028s | 0.030s | 1.9x |
| canonicalize | **0.020s** | 0.032s | 0.034s | 0.034s | 1.7x |
| cse | **0.017s** | 0.022s | 0.030s | 0.031s | 1.7x |
| canon,cse | **0.021s** | 0.035s | 0.034s | 0.036s | 1.7x |
| f(canon) | **0.021s** | 0.034s | 0.029s | 0.035s | 1.4x |
| f(cse) | **0.019s** | 0.023s | 0.028s | 0.031s | 1.5x |
| f(canon,cse) | **0.019s** | 0.032s | 0.025s | 0.030s | 1.3x |

这一规模两边内存都在 24–43 MiB 之间。

### CPU 工作量：退役指令数（10000x80，单位 G = 10⁹ 条）

| 模式 | uno-opt 多线程 | uno-opt 单线程 | mlir-opt 多线程 | mlir-opt 单线程 |
|---|---|---|---|---|
| parse+print | 21.33 | 21.22 | 27.68 | 28.91 |
| canonicalize | 37.49 | 36.61 | 26.00 | 26.90 |
| cse | 22.42 | 20.94 | 27.51 | 28.45 |

- 只读写、cse：uno-opt 用的指令比 mlir-opt 少。
- canonicalize：uno-opt 多用约 36%。主要花在把 `Operation` 转成 op 结构体（`TryFrom`）和属性复制上，这是单线程 canonicalize 仍比 mlir-opt 慢的原因。
- 多线程版本的指令数和单线程接近，说明并行几乎没有额外开销。

复现：`/usr/bin/time -l <uno-opt> [pass] <input> -o /dev/null`，看 `instructions retired`。

---

## 三、小结

- **结果**：在 bench 用到的 func / arith / scf / memref 上，输出与 mlir-opt 逐字一致。全部 fixture 上，canonicalize 仍有 243 个文件、cse 有 108 个文件比 mlir-opt 少做了优化，正在补规则。
- **多线程**：各规模、各 pass 都快于 mlir-opt。41 MiB 输入上快 2.3–10 倍，0.5 MiB 的小输入也快 1.3–1.9 倍。
- **单线程**：只读写和 cse 快于 mlir-opt，canonicalize 仍慢（2.00s 对 1.49s）。
- **内存**：峰值约为 mlir-opt 的 2 倍。

## 复现

```sh
cargo build --profile dist --bin uno-opt                   # target/dist/uno-opt；bench.py 缺省用它
python3 scripts/bench/bench.py --sizes 200x50,2000x50,10000x80 --repeat 5
python3 scripts/bench/quality.py target/dist/uno-opt 200x50,2000x50,10000x80
python3 scripts/bench/fixture_quality.py target/dist/uno-opt
```

bench.py 用 `OPT=<路径>` 可以指定别的 uno-opt。mlir-opt 的路径写在各脚本开头。
