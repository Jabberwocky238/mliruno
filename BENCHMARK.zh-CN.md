# mliruno 基准测试

[English](BENCHMARK.md) | 中文

测于 2026-12-15 深夜至 12-16 凌晨，三部分用的提交不同，各节写明。一共测三件事：

1. **产物速度**：同一份 Rust 代码，用 mliruno 后端和用 LLVM 编出来，谁跑得快。
2. **编译速度**：编这些 Rust crate 要多久；编 mliruno 自己要多久。
3. **uno-opt 对 mlir-opt**：读入、变换、打印 MLIR 的速度和结果。

| 结论 | |
| --- | --- |
| 产物速度（aarch64，release） | 和 LLVM 大致持平：57 项几何平均 **0.96–0.99**（两场测量，小于 1 为更快），最差的 regex 慢 54% |
| 编 21 个 crate 的耗时 | release 是 LLVM 的 **1.03 倍**，debug 是 **1.1–1.3 倍** |
| debug 产物速度 | 比 LLVM 的 debug 产物快一倍（几何平均 0.48） |
| uno-opt，41 MiB 输入 | 比 mlir-opt 快 **3–9 倍**；0.5 MiB 的小输入反而慢 5–30% |

## 环境

Apple M5 Max（18 核：6 性能核 + 12 能效核），128 GiB 内存，macOS 26.6。产物在本机的 aarch64 Linux 容器里原生运行。
对照：rustc nightly 自带的 LLVM；mlir-opt 为 LLVM 23.1.5 的优化构建。

测量时机器上还有别的编译任务，计时期间它们被限制在能效核上，但没有完全停掉。除注明外，时间都取多轮里的最小值。

## 一、产物速度

mliruno 提交 `7c2f45a46`，目标 aarch64-unknown-linux-gnu，`--release`。

- 21 项取自真实 crate 的热点（regex-lite、serde_json、miniz_oxide、sha2、hashbrown、libm、ryu 等），36 项是小算子（`op_*`），每项测一类运算。
- 两边交替跑 8 轮取最小值。57 项的计算结果全部和 LLVM 一致。
- 误差：同一个二进制跑两遍（前一版 `d30937e51` 上测的），几何平均差 0.04%；单项多在 2% 以内，个别到 5%。**不同场次之间差别更大**：同一对二进制在另一场测得几何平均 0.985，而不是 0.964，
  所以和 LLVM 的总体差距只能说在 2% 上下；比较两个版本要看同一场里交替跑的结果。

倍数 = mliruno ÷ LLVM，**小于 1 表示 mliruno 更快**。几何平均：crate 内核 1.070，小算子 0.908，全部 0.964。

### crate 内核

| 内核 | mliruno ms | LLVM ms | 倍数 |
| --- | --- | --- | --- |
| regex | 61.58 | 40.11 | **1.54** |
| json | 88.35 | 67.91 | **1.30** |
| sha1 | 16.52 | 14.03 | **1.18** |
| map | 33.89 | 29.65 | **1.14** |
| deflate | 20.11 | 17.68 | **1.14** |
| sort | 61.88 | 55.05 | **1.12** |
| ryu | 38.17 | 34.38 | **1.11** |
| libm | 30.08 | 27.68 | 1.09 |
| sip | 2.85 | 2.68 | 1.06 |
| rand | 21.74 | 20.74 | 1.05 |
| crc32 | 2.79 | 2.71 | 1.03 |
| b64 | 1.01 | 0.98 | 1.03 |
| xxh64 | 0.64 | 0.63 | 1.01 |
| adler32 | 1.98 | 1.97 | 1.01 |
| sea | 1.33 | 1.32 | 1.01 |
| itoa | 25.77 | 25.70 | 1.00 |
| fnv | 4.42 | 4.51 | 0.98 |
| xxh3 | 0.35 | 0.36 | 0.98 |
| hex | 11.34 | 11.83 | 0.96 |
| sha512 | 16.98 | 17.80 | 0.95 |
| sha256 | 27.12 | 28.60 | 0.95 |

### 小算子

| 内核 | mliruno ms | LLVM ms | 倍数 |
| --- | --- | --- | --- |
| op_sdiv_const | 0.44 | 0.35 | **1.27** |
| op_struct_aos | 0.93 | 0.87 | 1.07 |
| op_bsearch | 2.04 | 1.93 | 1.06 |
| op_mulhi64 | 0.13 | 0.13 | 1.04 |
| op_switch_table | 4.61 | 4.53 | 1.02 |
| op_udiv_const | 0.36 | 0.35 | 1.02 |
| op_bswap | 0.19 | 0.18 | 1.01 |
| op_f32ops | 7.13 | 7.13 | 1.00 |
| op_fconv | 1.05 | 1.05 | 1.00 |
| op_fmul_div | 2.54 | 2.54 | 1.00 |
| op_fcmp | 3.89 | 3.91 | 1.00 |
| op_div32_const | 0.30 | 0.31 | 1.00 |
| op_sum_u8 | 0.36 | 0.37 | 0.99 |
| op_rotate | 1.47 | 1.48 | 0.99 |
| op_add64 | 0.15 | 0.15 | 0.99 |
| op_matmul4 | 1.54 | 1.56 | 0.99 |
| op_mul64 | 0.37 | 0.38 | 0.99 |
| op_saturate | 1.95 | 1.98 | 0.98 |
| op_mul128 | 0.26 | 0.27 | 0.98 |
| op_dyn_calls | 4.16 | 4.23 | 0.98 |
| op_stride_load | 0.21 | 0.21 | 0.98 |
| op_mul32 | 0.18 | 0.19 | 0.98 |
| op_bitcount | 0.62 | 0.64 | 0.97 |
| op_rotate32 | 2.86 | 2.96 | 0.97 |
| op_switch_dense | 25.14 | 26.11 | 0.96 |
| op_calls | 0.70 | 0.73 | 0.96 |
| op_shift_var | 1.96 | 2.06 | 0.95 |
| op_memcpy_big | 0.61 | 0.64 | 0.95 |
| op_fadd | 2.20 | 2.32 | 0.95 |
| op_memset | 0.38 | 0.41 | 0.94 |
| op_bounds | 0.43 | 0.49 | 0.87 |
| op_sext_zext | 0.49 | 0.62 | 0.79 |
| op_branchy | 7.95 | 11.69 | 0.68 |
| op_minmax | 1.13 | 2.14 | 0.53 |
| op_udiv_var | 0.12 | 0.34 | 0.36 |
| op_memcpy_small | 0.07 | 0.19 | 0.35 |

慢得最多的几项，原因：

- **regex**：热循环里栈读写太多，LLVM 把这些值留在寄存器里。
- **json**：插入 BTreeMap 时整块复制数值，栈帧也大。
- **op_sdiv_const**：LLVM 每圈处理 8 个元素并向量化累加。这一版里还带着一处让它再慢 6% 的改动，已在 `c2548c189` 撤掉。
- **sha1、deflate、map**：位运算形状、栈读写和多余的扩展指令。

历史（同样的 21 项 crate 内核，12-14 起加上小算子）：12-13 为 2.12，12-14 凌晨 1.86，12-14 晚 0.978，12-16 零点 0.975（`d30937e51`），本次 0.964。

## 二、编译速度

### 编 21 个 crate

后端提交 `7c2f45a46`。连依赖从零编，cargo 并行，`-Zthreads=18`；每种配置逐个跑，交替 7 轮。

| | mliruno（最快 / 中位） | LLVM（最快 / 中位） | 倍数（最快 / 中位） | 单个 crate 的几何平均 | 最慢的 crate |
| --- | --- | --- | --- | --- | --- |
| release | 4.5 s / 5.3 s | 4.4 s / 5.2 s | 1.03 / 1.02 | 1.3 | regex-lite：1.7 s 对 0.7 s |
| debug | 4.2 s / 5.0 s | 3.7 s / 3.9 s | 1.12 / 1.28 | 1.6 | sha2：0.29 s 对 0.05 s |

机器不够空闲，轮与轮之间差别大，所以同时给出中位数；单个 crate 的数字取各轮最小值，更稳。

debug 之前也跑整条 release 优化流水线（`f65c7e85a`：单个 crate 的几何平均是 LLVM 的 2.9 倍，sha2 要 1.5 s）。现在只做选指令需要的几步和便宜的清理。
代价是 debug 产物比原来慢 3.6 倍，但仍比 LLVM 的 debug 产物快一倍（57 项几何平均 0.48，结果全部一致）。

### 编 mliruno 自己

提交 `f65c7e85a`，目标目录清空，编整个 rustc 后端（release）：墙钟 4 分 06 秒，CPU 20.5 分钟，内存峰值 26 GB。
其中 `mlirformat`（七千多个 op）2 分 09 秒，`mlirpass` 41 秒，后端本体含链接 1 分 52 秒。

## 三、uno-opt 对 mlir-opt

提交 `d30937e51`，`--profile dist`（release + fat LTO + 单个代码生成单元）。输入由 `scripts/bench/gen.py` 生成：`func` + `arith` + `scf` + `memref`，
故意放很多冗余（重复常量、`x + 0`、相同的表达式），让规范化和 cse 有活干。

### 结果是否一样

- **基准输入**：三种规模 × 七种 pass 组合，21 种全部和 mlir-opt 逐字一致。
- **上游用例**：MLIR 上游测试里的 2357 个文件，逐个对比输出：

| 模式 | 逐字一致 | 12-06 时 | 不一致，op 数相同 | uno-opt 剩下的 op 更多 | uno-opt 剩下的 op 更少 | 读不进 |
| --- | --- | --- | --- | --- | --- | --- |
| 只读入再打印 | **1876** | 1334 | 20 | — | 1 | 460 |
| canonicalize | **1756** | 1023 | 41 | 70 | 27 | 462 |
| cse | **1820** | 1224 | 16 | 37 | 24 | 460 |

"读不进"是用到还不支持的方言（spirv、omp、acc 等）或格式。"剩下更多"是 uno-opt 少做了优化。canonicalize 一行另有 1 个文件 mlir-opt 自己失败。

### 速度

每组跑 5 次取最好值，格子里是墙钟时间 / 内存峰值。倍数 = mlir-opt 多线程 ÷ uno-opt 多线程，**大于 1 表示 uno-opt 更快**。

**10000 个函数，41 MiB**

| pass | uno-opt 多线程 | uno-opt 单线程 | mlir-opt 多线程 | mlir-opt 单线程 | 倍数 |
| --- | --- | --- | --- | --- | --- |
| parse+print | 0.159s / 733 MiB | 0.854s / 701 MiB | 1.451s / 431 MiB | 1.616s / 462 MiB | 9.11 |
| canonicalize | 0.340s / 683 MiB | 1.154s / 606 MiB | 1.657s / 442 MiB | 1.722s / 476 MiB | 4.87 |
| cse | 0.345s / 728 MiB | 0.999s / 654 MiB | 1.428s / 410 MiB | 1.558s / 443 MiB | 4.14 |
| canon,cse | 0.413s / 678 MiB | 1.222s / 606 MiB | 1.657s / 442 MiB | 1.737s / 476 MiB | 4.02 |
| f(canon) | 0.343s / 681 MiB | 1.150s / 606 MiB | 1.055s / 389 MiB | 1.441s / 423 MiB | 3.07 |
| f(cse) | 0.339s / 728 MiB | 1.001s / 653 MiB | 1.237s / 425 MiB | 1.563s / 457 MiB | 3.65 |
| f(canon,cse) | 0.344s / 672 MiB | 1.167s / 606 MiB | 1.047s / 403 MiB | 1.469s / 436 MiB | 3.05 |

**2000 个函数，5.4 MiB**

| pass | uno-opt 多线程 | uno-opt 单线程 | mlir-opt 多线程 | mlir-opt 单线程 | 倍数 |
| --- | --- | --- | --- | --- | --- |
| parse+print | 0.046s / 128 MiB | 0.134s / 113 MiB | 0.169s / 77 MiB | 0.189s / 80 MiB | 3.71 |
| canonicalize | 0.075s / 155 MiB | 0.179s / 104 MiB | 0.198s / 84 MiB | 0.207s / 88 MiB | 2.65 |
| cse | 0.071s / 155 MiB | 0.157s / 109 MiB | 0.172s / 77 MiB | 0.187s / 80 MiB | 2.44 |
| canon,cse | 0.087s / 157 MiB | 0.193s / 105 MiB | 0.203s / 85 MiB | 0.215s / 88 MiB | 2.34 |
| f(canon) | 0.076s / 158 MiB | 0.179s / 104 MiB | 0.131s / 76 MiB | 0.189s / 78 MiB | 1.73 |
| f(cse) | 0.071s / 154 MiB | 0.156s / 109 MiB | 0.153s / 80 MiB | 0.192s / 83 MiB | 2.15 |
| f(canon,cse) | 0.077s / 156 MiB | 0.186s / 104 MiB | 0.133s / 79 MiB | 0.194s / 80 MiB | 1.73 |

**200 个函数，0.5 MiB**

| pass | uno-opt 多线程 | uno-opt 单线程 | mlir-opt 多线程 | mlir-opt 单线程 | 倍数 |
| --- | --- | --- | --- | --- | --- |
| parse+print | 0.028s / 35 MiB | 0.034s / 34 MiB | 0.027s / 32 MiB | 0.028s / 32 MiB | 0.95 |
| canonicalize | 0.031s / 42 MiB | 0.038s / 38 MiB | 0.028s / 33 MiB | 0.028s / 33 MiB | 0.90 |
| cse | 0.029s / 40 MiB | 0.034s / 36 MiB | 0.025s / 31 MiB | 0.026s / 31 MiB | 0.86 |
| canon,cse | 0.030s / 41 MiB | 0.039s / 38 MiB | 0.029s / 34 MiB | 0.029s / 34 MiB | 0.94 |
| f(canon) | 0.029s / 41 MiB | 0.038s / 38 MiB | 0.022s / 33 MiB | 0.027s / 32 MiB | 0.77 |
| f(cse) | 0.030s / 40 MiB | 0.036s / 36 MiB | 0.024s / 32 MiB | 0.026s / 32 MiB | 0.78 |
| f(canon,cse) | 0.029s / 41 MiB | 0.038s / 38 MiB | 0.023s / 34 MiB | 0.027s / 33 MiB | 0.78 |

- **大输入**：多线程快 3–9 倍，单线程也快于 mlir-opt 单线程。
- **小输入**：慢 5–30%。时间几乎全花在启动上：空文件 uno-opt 要 27.5 ms，mlir-opt 8.9 ms，其中约 19 ms 是登记全部方言的 op。12-06 时这一组还是 uno-opt 快，之后变慢，正在修。
- **内存**：大输入约为 mlir-opt 的 1.5–1.8 倍。

退役指令数（41 MiB 输入，单位 10⁹ 条，多线程；这个数受机器负载影响小）：

| 模式 | uno-opt | mlir-opt |
| --- | --- | --- |
| 只读入再打印 | 20.6 | 27.8 |
| canonicalize | 25.2 | 26.0 |
| cse | 22.4 | 27.6 |

## 复现

uno-opt：

```sh
cargo build --profile dist --bin uno-opt
python3 scripts/bench/bench.py --sizes 200x50,2000x50,10000x80 --repeat 5
python3 scripts/bench/quality.py target/dist/uno-opt 200x50,2000x50,10000x80
python3 scripts/bench/fixture_quality.py target/dist/uno-opt
```

`bench.py` 用 `OPT=<路径>` 指定别的 uno-opt；mlir-opt 的路径写在各脚本开头。

产物速度与编译速度：内核代码和脚本还没有进仓库（在测试机的 `~/.cache/mliruno-bench/work`），所以这两节目前只能看，不能在别处复现。
