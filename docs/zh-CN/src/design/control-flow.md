# 地址与控制流

以下规则适用于所有目标方言（aarch64、riscv、x86……）。

## 统一 fixup

x86 指令不定长，编码时块偏移未知。所以 mliruno 编码时从不计算地址：

1. op 在地址字段填 0，向 `McOut` 登记 `Fixup { at, kind, target, addend }`。`at` 是指令内的字节偏移；
   `target` 是 `Block(BlockId)` 或 `Symbol(..)`。
2. `FixupKind` 由方言定义，与目标文件格式无关：aarch64 `Branch26`、`CondBr19`、`AdrpPage21`、`Lo12`……；x86 `Rel8`、`Rel32`、`Abs64`……
3. 方言经 `Dialect::fixups()` 提供 `Fixups::apply(&Fixup, target_addr, &mut bytes)`，自己检查范围，也自己处理 PC 基准
   （aarch64 是指令起点，x86 是指令末尾）。

对一个 region 执行 `print_mc`：

```text
各 op 独立编码（可并行）
  → 长度前缀和得到块偏移
  → 目标是块的 fixup 当场回填
  → 目标是符号的 fixup 交给 mlirtarget（成为重定位）
```

**格式层不做松弛。** 放不下的 fixup 是指向该 op 的 `PrintError`。远近跳转是不同的 op（x86 `jmp_rel8` / `jmp_rel32`），
二者之间的改写归 `mlirpass`。riscv 在寄存器分配之后改写够不着的条件跳转；x86 选指令固定用 `rel32`；
aarch64 还没有，条件跳转超出范围会报错。

## 显式的 CFG 边

LLVM MIR 允许块尾隐式落空到布局上的后继，CFG 要靠 `analyzeBranch` 反推，长期是 bug 的来源。mliruno 采用 Cranelift 的思路：
所有边显式、与布局无关。

- 条件跳转（`b.cond`、`cbz`、`tbz`、x86 `jcc`）有两个 successor：跳转目标和落空目标。落空目标**必须**是布局上的下一块，
  `print_mc` 会检查。汇编只打印跳转目标。
- 没有终结指令的块，解析器会插入 `<ns>.fallthrough ^next(..)`：0 字节、汇编不打印，只承载边和块参数。
- 块布局由 pass 改变，之后再反转条件、补 `b` 或删掉多余的 `fallthrough`。

## 寄存器跨块

- 每个块单独跟踪**寄存器单元 → 当前值**；块内先用后定义的单元成为块参数。
- 整个 region 读完后沿边做不动点传播：目标块的参数由前驱中该单元的当前值提供；前驱也没有时给前驱也加块参数。
  最后填入每个跳转的 successor operand。
- 约定：跳转 op 的**最后 n 个 operand 分组**依次是它 n 个 successor 的块参数；落空目标用 `McOut::falls_to` 声明。

## 解析时取块

- 汇编：标签 `foo:` 开始新块；`p.label(name)` 返回或新建 `BlockId`（允许前向引用）。
- 机器码：两遍。第一遍解码进临时 `SsaCfg`，记下各指令偏移和 `p.target(pc_rel)` 的目标；在目标处和终结指令后切块。
  第二遍正式解码，`p.target` 返回块。超出范围的目标按调用方给的重定位表变成符号。

## 符号

- op 字段存符号属性加 `addend`（IR 写 `@foo+8`，汇编写 `foo+8`）。PC 相对目标（`bl`、`adr`、`adrp`）是 `PcRel`：
  "符号或已知偏移"。反汇编得到已知偏移，直接编码。
- aarch64 的 `:lo12:foo` 不另设 op：`add` 的立即数和无符号偏移访存的偏移是"数或 `:lo12:` 符号"（`Lo12`）。

## 目标指令怎样划分成 op

- **一个 op = 一种语义。** 只是编码不同的写法合成一个 op，用字段区分：立即数还是符号；由值决定的编码
  （aarch64 `ldr` 缩放与 `ldur` 不缩放，另有"强制不缩放"标记保证逐字节往返）；数据寄存器的种类。
- 只差一个参数的同一种运算，参数做属性（同 `arith.cmpi` 的谓词）：舍入方式、有无符号、条件码。
- 仍分开的：operand / 结果的个数或种类不同（前后变址回写、寄存器偏移），或语义不同（零扩展与符号扩展）。
- 寄存器在值的类型上。**读的位宽由 op 决定**（同 LLVM 的子寄存器编号）：写 `x0`、读 `w0` 用同一个值，不插视图 op。
