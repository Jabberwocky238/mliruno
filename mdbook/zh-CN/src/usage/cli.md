# 命令行工具

## `uno-opt`——在 IR 文字上跑 pass

`uno-opt` 读入 IR 文字，按管线运行 pass 后打印（对应 `mlir-opt`）。

```sh
uno-opt input.mlir --canonicalize --cse              # 按命令行顺序执行
uno-opt input.mlir --pass-pipeline='builtin.module(func.func(canonicalize,cse))'
uno-opt input.mlir --canonicalize="region-simplify=aggressive"
uno-opt input.mlir --mlir-print-op-generic           # 用通用格式打印
uno-opt input.mlir --split-input-file                # 按 `// -----` 切段分别处理
uno-opt input.mlir --mlir-disable-threading          # 用 ThreadSingle（缺省线程池）
uno-opt input.mlir --mlir-timing                     # 在 stderr 打印各阶段耗时
cat input.mlir | uno-opt - -o out.mlir
```

| 选项 | 含义 |
| --- | --- |
| `[input]` | 输入文件；缺省或 `-` 为 stdin |
| `-o <文件>` | 输出文件；缺省或 `-` 为 stdout |
| `--pass-pipeline=<管线>` | 文本管线；带括号的 op 名表示"嵌套到这类 op 上并行" |
| `--canonicalize[=选项]` | 规范化；选项 `region-simplify=normal\|aggressive` |
| `--cse`、`--trivial-dce`、`--mem2reg` | 公共子表达式消除、死代码消除、内存槽提升 |
| `--mlir-print-op-generic` | 通用格式 |
| `--split-input-file` | 按 `// -----` 切段 |
| `--mlir-disable-threading` | 单线程执行器 |
| `--mlir-timing` | 解析 / 各管线 / 打印的耗时 |

输入没有外层 `module`（顶层直接是 `func.func` 等）时，管线里的 `builtin.module(..)` 指顶层。

## `uno-mc`——汇编与反汇编

`uno-mc` 使用目标方言的 `AsmParse`/`AsmPrint` 与 `MCParse`/`MCPrint`。选项名照 `llvm-mc`。

```sh
echo 'add x0, x1, #16' | uno-mc --triple=aarch64 --show-encoding
#   add x0, x1, #16          // encoding: [0x20,0x40,0x00,0x91]

echo '0x20 0x40 0x00 0x91' | uno-mc --triple=aarch64 --disassemble
echo 'c.addi a0, 1' | uno-mc --triple=riscv64 --mattr=+c --show-encoding
```

| 选项 | 含义 |
| --- | --- |
| `--triple` / `--arch` | `aarch64`、`riscv64`、`riscv32`、`x86_64`（只看架构部分） |
| `--mattr=+c,+m` | 扩展；不认识的忽略 |
| `--show-encoding` | 每条指令后附编码 |
| `--disassemble` | 输入是文本形式的字节（`0x20 0x40`、`[0x20,0x40]`、十进制） |
| `-o <文件>` | 输出文件 |

## `uno-readelf`——查看 ELF 文件

选项照 `llvm-readelf`（`-h` 是文件头；帮助只有 `--help`）。

```sh
uno-readelf -h a.out        # 文件头
uno-readelf -S a.o          # 节头表
uno-readelf -s -r a.o       # 符号与重定位
uno-readelf -a a.out        # -h -l -S -s -r
uno-readelf -x .text a.o    # 节的十六进制转储
```

| 选项 | 含义 |
| --- | --- |
| `-h` | 文件头 |
| `-l` / `--segments` | 程序头与节 → 段映射 |
| `-S` / `--sections` | 节头表 |
| `-s` / `--syms` | `.symtab` 与 `.dynsym` |
| `-r` / `--relocations` | 重定位 |
| `-g` | 节组（COMDAT） |
| `-x <节>` | 按节名或编号做十六进制转储（可多次） |
| `-e` / `-a` | `-h -l -S` / `-h -l -S -s -r` |
