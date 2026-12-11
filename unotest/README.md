# unotest

mliruno 的一致性测试集，仿照 [Test262](https://github.com/tc39/test262)：**一个文件只测一个点**，文件头用元数据说明测什么、怎么跑、
预期是什么；运行器 `run.py` 只依赖 Python 标准库和 mliruno 自己的工具（`uno-opt`、`uno-mc`），不用 FileCheck、lit 或任何 LLVM 工具。

正确性的基准是 SPEC 和这里的用例，不是 mlir-opt / llvm-mc 的输出（见 SPEC 第 2 节）。

## 目录

```
unotest/
  README.md        本文件：用例格式与写法
  features.txt     允许出现在 features 里的名字（方言、pass、目标），一行一个
  run.py           运行器
  test/
    format/<方言>/<op>/        IR 文字模式的解析、打印、往返
    pass/<pass 名>/            单个 pass 的效果
    target/<架构>/asm/         汇编文本（uno-mc 读写）
    target/<架构>/mc/          机器码编码（uno-mc --show-encoding）
```

文件名写清测的是什么（`custom-format.mlir`、`fold-zero.mlir`），报错类用例以 `-bad-` 或 `-error` 结尾一类的名字也写明。

## 文件格式

文件开头是元数据块：`---` 起、`---` 止，每行带该文件类型的注释前缀（`.mlir` 用 `//`；`.s` 用 `#` 或 `//`，按首行判断——aarch64 汇编只认 `//`），内容是 YAML 的一个子集。

```mlir
// ---
// description: arith.addi 的 custom 格式读入后原样打印
// spec: "6.8"
// features: [arith]
// flags: [roundtrip]
// ---

// CHECK: arith.addi %arg0, %arg1 : i32
func.func @f(%arg0: i32, %arg1: i32) -> i32 {
  %0 = arith.addi %arg0, %arg1 : i32
  return %0 : i32
}
```

### 元数据字段

| 字段 | 必填 | 含义 |
|---|---|---|
| `description` | 是 | 一句话：这个用例验证什么 |
| `info` | 否 | 补充说明，可用 `|` 写多行 |
| `spec` | 否 | 对应的 SPEC 小节号，如 `"6.9"` |
| `features` | 是 | 用到的方言 / pass / 目标，必须都在 `features.txt` 里；运行器可按它筛选（`--features`） |
| `flags` | 否 | 见下表 |
| `tool` | 否 | `uno-opt`（缺省）或 `uno-mc` |
| `args` | 否 | 传给工具的参数；`%s` 换成本文件路径。缺省时 `uno-opt` 为 `%s`，`uno-mc` 为 `%s` |
| `negative` | 否 | 预期失败，见下文 |

### flags

| flag | 含义 |
|---|---|
| `roundtrip` | 追加 `--verify-roundtrip`：输出要能读回，读回后再打印一致 |
| `generic` | 追加 `--mlir-print-op-generic` |
| `single-thread` | 追加 `--mlir-disable-threading`（只用于测单线程/多线程差异的用例，其余一律多线程跑） |

### 预期输出：CHECK 行

正文里的检查行（注释前缀之后）：

| 指令 | 含义 |
|---|---|
| `CHECK: 文本` | 从上一个匹配之后往下找，某一行包含这段文本 |
| `CHECK-NEXT: 文本` | 紧接上一个匹配的下一行包含这段文本 |
| `CHECK-NOT: 文本` | 在上一个匹配和下一个 CHECK 之间（或到输出末尾）不出现这段文本 |

文本按字面量比较（不支持正则和变量），比较前两边都把连续空白压成一个空格。没有 CHECK 行时只要求工具成功退出。

### 预期失败：negative

```mlir
// negative:
//   phase: parse
//   message: 类型不匹配
```

- `phase`：`parse`（读入）、`pass`（跑管线）、`emit`（写出 asm / mc）之一，目前只作分类记录。
- `message`：工具的 stderr 必须包含这段文本（同样压空白后比较）。
- 工具必须以非零状态退出，且不能是崩溃（被信号杀掉、Rust panic 都算失败）。

## 运行

```sh
# 先编工具（用自己的 target 目录，免得和别的会话互相覆盖）
CARGO_TARGET_DIR=/path/to/tgt cargo build --release --bin uno-opt --bin uno-mc

python3 unotest/run.py --bin /path/to/tgt/release              # 全部
python3 unotest/run.py --bin ... test/format/arith             # 只跑某个目录或文件
python3 unotest/run.py --bin ... --features riscv              # 只跑 features 含 riscv 的
python3 unotest/run.py --bin ... -v                            # 失败时打印命令、输出与原因
```

结果按 通过 / 失败 / 元数据错误 汇总，任何用例不通过时退出码为 1。

## 写用例的规矩

- 一个文件一个点。同一个 op 的不同方面（格式、折叠、报错）分成不同文件。
- `description` 写"验证什么"，不写"怎么做"。
- 预期失败的用例要写 `message`，只看退出码会把崩溃、无关错误也当成通过。
- 不依赖 LLVM 工具；需要对拍上游时用 `scripts/fixtures/upstream_run.py`，不放进这里。
