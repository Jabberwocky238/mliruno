# mliruno benchmarks

English | [中文](BENCHMARK.zh-CN.md)

Measured in the night of 2026-12-15 to 16. Three questions:

1. **Speed of the generated code**: the same Rust code compiled by the mliruno backend and by LLVM — which runs faster?
2. **Compile time**: how long those Rust crates take to compile, and how long mliruno itself takes.
3. **uno-opt against mlir-opt**: speed and results when reading, transforming and printing MLIR.

| result | |
| --- | --- |
| Generated code (aarch64, release) | About the same as LLVM: geometric mean **0.975** over 57 items (below 1 is faster); the worst, regex, is 52% slower |
| Compiling 21 crates | release **1.14×** as long; debug **1.8×** |
| uno-opt on 41 MiB of input | **3–9×** faster than mlir-opt; on a small 0.5 MiB input it is 5–30% slower |

## Setup

Apple M5 Max (18 cores: 6 performance + 12 efficiency), 128 GiB of memory, macOS 26.6. Generated code runs natively in an aarch64 Linux
container on the same machine. Compared with: the LLVM that ships with nightly rustc; mlir-opt from an optimized build of LLVM 23.1.5.

Other compile jobs were running on the machine. During timing they were confined to the efficiency cores but not stopped. Every time is the
minimum of several rounds.

## 1. Speed of the generated code

mliruno commit `d30937e51`, target aarch64-unknown-linux-gnu, `--release`.

- 21 items are hot spots of real crates (regex-lite, serde_json, miniz_oxide, sha2, hashbrown, libm, ryu and others); 36 are small operations
  (`op_*`), each testing one kind of computation.
- Both sides run in turn for 5 rounds; the minimum counts. All 57 items compute the same result as LLVM.
- Noise: the same mliruno binary run twice in the same session differs by 0.04% in the geometric mean; single items mostly by under 2%, a few by up to 5%.

Ratio = mliruno ÷ LLVM, **below 1 means mliruno is faster**. Geometric means: crate kernels 1.072, small operations 0.922, all 0.975.

### Crate kernels

| kernel | mliruno ms | LLVM ms | ratio |
| --- | --- | --- | --- |
| regex | 59.16 | 39.01 | **1.52** |
| json | 83.60 | 61.95 | **1.35** |
| sha1 | 15.57 | 13.11 | **1.19** |
| deflate | 19.01 | 16.60 | **1.15** |
| map | 30.69 | 27.06 | **1.13** |
| sort | 56.65 | 51.30 | **1.10** |
| ryu | 35.50 | 32.51 | 1.09 |
| libm | 29.41 | 27.24 | 1.08 |
| rand | 21.00 | 19.58 | 1.07 |
| sip | 2.66 | 2.52 | 1.06 |
| crc32 | 2.64 | 2.54 | 1.04 |
| b64 | 0.95 | 0.92 | 1.02 |
| itoa | 24.59 | 24.28 | 1.01 |
| xxh64 | 0.60 | 0.59 | 1.01 |
| sea | 1.25 | 1.24 | 1.01 |
| adler32 | 1.84 | 1.84 | 1.00 |
| fnv | 4.12 | 4.16 | 0.99 |
| xxh3 | 0.33 | 0.34 | 0.97 |
| hex | 10.97 | 11.30 | 0.97 |
| sha512 | 15.95 | 16.66 | 0.96 |
| sha256 | 25.50 | 26.87 | 0.95 |

### Small operations

| kernel | mliruno ms | LLVM ms | ratio |
| --- | --- | --- | --- |
| op_sdiv_const | 0.39 | 0.32 | **1.20** |
| op_saturate | 1.84 | 1.64 | **1.12** |
| op_mulhi64 | 0.13 | 0.12 | 1.07 |
| op_struct_aos | 0.88 | 0.83 | 1.07 |
| op_bsearch | 1.91 | 1.80 | 1.06 |
| op_dyn_calls | 4.13 | 3.95 | 1.05 |
| op_fmul_div | 2.39 | 2.34 | 1.02 |
| op_udiv_const | 0.33 | 0.33 | 1.02 |
| op_add64 | 0.14 | 0.14 | 1.02 |
| op_switch_table | 4.33 | 4.28 | 1.01 |
| op_bswap | 0.17 | 0.17 | 1.01 |
| op_fconv | 0.99 | 0.98 | 1.01 |
| op_f32ops | 6.70 | 6.66 | 1.01 |
| op_calls | 0.69 | 0.68 | 1.01 |
| op_mul32 | 0.17 | 0.17 | 1.00 |
| op_mul64 | 0.35 | 0.35 | 1.00 |
| op_memset | 0.38 | 0.38 | 1.00 |
| op_sum_u8 | 0.34 | 0.34 | 1.00 |
| op_fcmp | 3.65 | 3.66 | 1.00 |
| op_mul128 | 0.25 | 0.25 | 1.00 |
| op_switch_dense | 24.39 | 24.44 | 1.00 |
| op_rotate | 1.38 | 1.38 | 1.00 |
| op_rotate32 | 2.75 | 2.76 | 1.00 |
| op_memcpy_big | 0.60 | 0.60 | 0.99 |
| op_div32_const | 0.29 | 0.29 | 0.99 |
| op_matmul4 | 1.45 | 1.46 | 0.99 |
| op_stride_load | 0.19 | 0.20 | 0.99 |
| op_bitcount | 0.59 | 0.60 | 0.98 |
| op_fadd | 2.06 | 2.16 | 0.95 |
| op_shift_var | 1.83 | 1.94 | 0.95 |
| op_bounds | 0.40 | 0.46 | 0.88 |
| op_sext_zext | 0.46 | 0.58 | 0.80 |
| op_branchy | 7.59 | 10.86 | 0.70 |
| op_minmax | 1.06 | 2.01 | 0.53 |
| op_udiv_var | 0.12 | 0.32 | 0.36 |
| op_memcpy_small | 0.06 | 0.18 | 0.36 |

Why the slowest ones are slow:

- **regex**: too many stack reads and writes in the hot loop; LLVM keeps those values in registers.
- **json**: inserting into a BTreeMap copies whole values, and the stack frame is large.
- **op_sdiv_const**: LLVM handles 8 elements per iteration and vectorizes the sum.
- **sha1, deflate, map**: the shape of bit operations, stack traffic, redundant extensions.

History (the same 21 crate kernels; small operations added from 12-14): 2.12 on 12-13, 1.86 early on 12-14, 0.978 that evening.

## 2. Compile time

### 21 crates

Backend commit `f65c7e85a`. From scratch including dependencies, cargo in parallel, `-Zthreads=18`; one configuration at a time, 3 alternating rounds,
minimum.

| | mliruno | LLVM | ratio | geometric mean per crate | slowest crate |
| --- | --- | --- | --- | --- | --- |
| release | 3.5 s | 3.1 s | 1.14 | 1.3 | regex-lite: 2.2 s against 0.8 s |
| debug | 4.7 s | 2.5 s | 1.8 | 2.9 | sha2: 1.5 s against 0.06 s |

Debug is slow because at that commit debug builds ran the whole release pipeline.

### mliruno itself

Commit `f65c7e85a`, empty target directory, the whole rustc backend in release: 4 min 06 s of wall time, 20.5 min of CPU, 26 GB peak memory.
Of that `mlirformat` (more than seven thousand ops) took 2 min 09 s, `mlirpass` 41 s, the backend crate with linking 1 min 52 s.

## 3. uno-opt against mlir-opt

Commit `d30937e51`, `--profile dist` (release + fat LTO + one codegen unit). The input comes from `scripts/bench/gen.py`: `func` + `arith` + `scf` + `memref`
with a lot of deliberate redundancy (repeated constants, `x + 0`, identical expressions) so that canonicalize and cse have work to do.

### Are the results the same?

- **Benchmark input**: three sizes × seven pass combinations, all 21 identical to mlir-opt character by character.
- **Upstream tests**: 2357 files from MLIR's own test suite, outputs compared one by one:

| mode | identical | on 12-06 | different, same op count | uno-opt leaves more ops | uno-opt leaves fewer ops | cannot read |
| --- | --- | --- | --- | --- | --- | --- |
| read and print | **1876** | 1334 | 20 | — | 1 | 460 |
| canonicalize | **1756** | 1023 | 41 | 70 | 27 | 462 |
| cse | **1820** | 1224 | 16 | 37 | 24 | 460 |

"Cannot read" means the file uses a dialect (spirv, omp, acc …) or a format that is not supported. "Leaves more" means uno-opt optimizes less.
In the canonicalize row, mlir-opt itself fails on 1 more file.

### Speed

Best of 5 runs; each cell is wall time / peak memory. Speedup = mlir-opt ÷ uno-opt, both multi-threaded; **above 1 means uno-opt is faster**.

**10000 functions, 41 MiB**

| pass | uno-opt | uno-opt, 1 thread | mlir-opt | mlir-opt, 1 thread | speedup |
| --- | --- | --- | --- | --- | --- |
| parse+print | 0.159s / 733 MiB | 0.854s / 701 MiB | 1.451s / 431 MiB | 1.616s / 462 MiB | 9.11 |
| canonicalize | 0.340s / 683 MiB | 1.154s / 606 MiB | 1.657s / 442 MiB | 1.722s / 476 MiB | 4.87 |
| cse | 0.345s / 728 MiB | 0.999s / 654 MiB | 1.428s / 410 MiB | 1.558s / 443 MiB | 4.14 |
| canon,cse | 0.413s / 678 MiB | 1.222s / 606 MiB | 1.657s / 442 MiB | 1.737s / 476 MiB | 4.02 |
| f(canon) | 0.343s / 681 MiB | 1.150s / 606 MiB | 1.055s / 389 MiB | 1.441s / 423 MiB | 3.07 |
| f(cse) | 0.339s / 728 MiB | 1.001s / 653 MiB | 1.237s / 425 MiB | 1.563s / 457 MiB | 3.65 |
| f(canon,cse) | 0.344s / 672 MiB | 1.167s / 606 MiB | 1.047s / 403 MiB | 1.469s / 436 MiB | 3.05 |

**2000 functions, 5.4 MiB**

| pass | uno-opt | uno-opt, 1 thread | mlir-opt | mlir-opt, 1 thread | speedup |
| --- | --- | --- | --- | --- | --- |
| parse+print | 0.046s / 128 MiB | 0.134s / 113 MiB | 0.169s / 77 MiB | 0.189s / 80 MiB | 3.71 |
| canonicalize | 0.075s / 155 MiB | 0.179s / 104 MiB | 0.198s / 84 MiB | 0.207s / 88 MiB | 2.65 |
| cse | 0.071s / 155 MiB | 0.157s / 109 MiB | 0.172s / 77 MiB | 0.187s / 80 MiB | 2.44 |
| canon,cse | 0.087s / 157 MiB | 0.193s / 105 MiB | 0.203s / 85 MiB | 0.215s / 88 MiB | 2.34 |
| f(canon) | 0.076s / 158 MiB | 0.179s / 104 MiB | 0.131s / 76 MiB | 0.189s / 78 MiB | 1.73 |
| f(cse) | 0.071s / 154 MiB | 0.156s / 109 MiB | 0.153s / 80 MiB | 0.192s / 83 MiB | 2.15 |
| f(canon,cse) | 0.077s / 156 MiB | 0.186s / 104 MiB | 0.133s / 79 MiB | 0.194s / 80 MiB | 1.73 |

**200 functions, 0.5 MiB**

| pass | uno-opt | uno-opt, 1 thread | mlir-opt | mlir-opt, 1 thread | speedup |
| --- | --- | --- | --- | --- | --- |
| parse+print | 0.028s / 35 MiB | 0.034s / 34 MiB | 0.027s / 32 MiB | 0.028s / 32 MiB | 0.95 |
| canonicalize | 0.031s / 42 MiB | 0.038s / 38 MiB | 0.028s / 33 MiB | 0.028s / 33 MiB | 0.90 |
| cse | 0.029s / 40 MiB | 0.034s / 36 MiB | 0.025s / 31 MiB | 0.026s / 31 MiB | 0.86 |
| canon,cse | 0.030s / 41 MiB | 0.039s / 38 MiB | 0.029s / 34 MiB | 0.029s / 34 MiB | 0.94 |
| f(canon) | 0.029s / 41 MiB | 0.038s / 38 MiB | 0.022s / 33 MiB | 0.027s / 32 MiB | 0.77 |
| f(cse) | 0.030s / 40 MiB | 0.036s / 36 MiB | 0.024s / 32 MiB | 0.026s / 32 MiB | 0.78 |
| f(canon,cse) | 0.029s / 41 MiB | 0.038s / 38 MiB | 0.023s / 34 MiB | 0.027s / 33 MiB | 0.78 |

- **Large input**: 3–9× faster with threads, and faster than single-threaded mlir-opt with one thread too.
- **Small input**: 5–30% slower. Nearly all of the time is start-up: on an empty file uno-opt takes 27.5 ms and mlir-opt 8.9 ms, about 19 ms of it
  registering the ops of every dialect. On 12-06 uno-opt still won this group; it has become slower since, and a fix is in progress.
- **Memory**: about 1.5–1.8× that of mlir-opt on large input.

Instructions retired (41 MiB input, in 10⁹, multi-threaded; this number depends little on machine load):

| mode | uno-opt | mlir-opt |
| --- | --- | --- |
| read and print | 20.6 | 27.8 |
| canonicalize | 25.2 | 26.0 |
| cse | 22.4 | 27.6 |

## Reproducing

uno-opt:

```sh
cargo build --profile dist --bin uno-opt
python3 scripts/bench/bench.py --sizes 200x50,2000x50,10000x80 --repeat 5
python3 scripts/bench/quality.py target/dist/uno-opt 200x50,2000x50,10000x80
python3 scripts/bench/fixture_quality.py target/dist/uno-opt
```

`OPT=<path>` makes `bench.py` use another uno-opt; the path of mlir-opt is at the top of each script.

Generated code and compile time: the kernels and scripts are not in the repository yet (they live in `~/.cache/mliruno-bench/work` on the test machine), so for
now those two sections cannot be reproduced elsewhere.
