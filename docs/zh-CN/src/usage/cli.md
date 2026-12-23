# 命令行工具

每个工具的完整选项用 `--help` 看，下面只列常用的。

## `uno-opt`——在 IR 文字上跑 pass

`uno-opt` 读入 IR 文字，按管线运行 pass 后打印（对应 `mlir-opt`）。

```sh
uno-opt input.mlir --canonicalize --cse              # 按命令行顺序执行
uno-opt input.mlir --pass-pipeline='builtin.module(func.func(canonicalize,cse))'
uno-opt input.mlir --canonicalize="region-simplify=aggressive"
uno-opt input.mlir --mlir-print-op-generic           # 用通用格式打印
uno-opt input.mlir --split-input-file                # 按 `// -----` 切段分别处理
uno-opt input.mlir --mlir-disable-threading          # 用 SingleThreadExecutor（缺省线程池）
uno-opt input.mlir --mlir-timing                     # 在 stderr 打印各阶段耗时
cat input.mlir | uno-opt - -o out.mlir
```

| 选项 | 含义 |
| --- | --- |
| `[input]` | 输入文件；缺省或 `-` 为 stdin |
| `-o <文件>` | 输出文件；缺省或 `-` 为 stdout |
| `-p`、`--pass-pipeline=<管线>` | 文本管线；带括号的 op 名表示"嵌套到这类 op 上并行" |
| `--canonicalize[=选项]` | 规范化；选项 `region-simplify=normal\|aggressive` |
| `--cse`、`--trivial-dce`、`--mem2reg` | 公共子表达式消除、死代码消除、内存槽提升 |
| `--mlir-print-op-generic` | 通用格式 |
| `--split-input-file` | 按 `// -----` 切段 |
| `--mlir-disable-threading` | 单线程执行器 |
| `--mlir-timing` | 解析 / 各管线 / 打印的耗时 |
| `--verify` | 管线前后各查一次 op 约束、支配关系和符号引用 |
| `--verify-diagnostics` | 核对输入里的 `expected-error` 注释 |
| `--verify-roundtrip` | 打印、再解析、再打印，两次必须一致 |
| `--target`、`--march`、`--mabi` | `-c` / `-S` 的目标机器 |
| `-c`、`-S` | 不打印 IR，写目标文件 / 汇编 |

输入没有外层 `module`（顶层直接是 `func.func` 等）时，跑管线期间临时套一个，跑完拆掉，同 `mlir-opt`。

### 从 IR 到目标文件

没有编译器驱动，也没有 `-O`：流水线要写全。

```sh
uno-opt x.mlir --target=riscv32 --march=rv32imafdc --mabi=ilp32d -c -o x.o \
  -p 'builtin.module(llvm-sroa{ptr-bits=32},mem2reg,instcombine,cse,convert-llvm-to-riscv{march=rv32imafdc abi=ilp32d},riscv-regalloc{march=rv32imafdc})'
```

从 `arith` / `scf` 开始的，前段换成 `convert-scf-to-cf,convert-arith-to-riscv{..}`。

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
| `--triple` / `--arch` | `aarch64`、`riscv64`、`riscv32`、`x86_64`、`i386`（只看架构部分） |
| `--mattr=+c,+m` | 扩展；不认识的忽略 |
| `--show-encoding` | 每条指令后附编码 |
| `--filetype=obj` | 写 ELF 目标文件而不是文本；`--target-abi` 定 RISC-V 的浮点调用约定 |
| `--disassemble` | 输入是文本形式的字节（`0x20 0x40`、`[0x20,0x40]`、十进制） |
| `-o <文件>` | 输出文件 |

## `uno-ld`——链接

ELF 静态链接器（对应 `ld.lld`）。它不自动加任何东西，`crt1.o`、`libc.a` 等要自己给。

```sh
uno-ld -o a.out crt1.o crti.o main.o -L/usr/lib/musl -lc crtn.o
uno-ld -T link.ld -o firmware.elf start.o main.o
```

| 选项 | 含义 |
| --- | --- |
| `-o <文件>` | 输出文件（缺省 `a.out`） |
| `-e <符号>` | 入口符号 |
| `-T <脚本>` | 链接脚本 |
| `-L <目录>`、`-l <名字>` | 库搜索目录、链接 `lib<名字>.a` |
| `-m <仿真名>` | `aarch64linux`、`elf_x86_64`、`elf_i386`、`elf64lriscv`、`elf32lriscv`；缺省看第一个 `.o` |
| `--relax`、`--no-relax` | 链接松弛（缺省开） |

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
