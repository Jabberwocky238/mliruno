# 机器指令 op：asmfmt 与 mcfmt

目标指令就是额外实现了汇编和机器码 trait 的普通 op。op 宏从另外两段字符串生成它们：

| 参数 | 生成 |
| --- | --- |
| `asmfmt = "..."` | `AsmParse` / `AsmPrint`（以及 `AsmParse::MNEMONICS`） |
| `mcfmt = "..."` | `MCParse` / `MCPrint`（以及 `MCParse::MATCH`） |

宏只管**一种汇编写法对应一种编码**的 op。其余对着同样的 trait 手写——也可以只手写其中一个。

## 寄存器类

寄存器是值的类型。寄存器类是实现了 `mlirformat::Reg` 的 Rust 类型：

```rust
pub trait Reg: Sized + Copy + Default {
    fn from_type(t: &Type<'_>) -> Result<Self, ()>;   // !myisa.r<5> → R(5)；!myisa.r → 虚拟寄存器
    fn to_type(self) -> Type<'static>;
    fn asm_name(&self) -> Option<String>;               // "r5"；虚拟寄存器为 None
    fn from_asm(s: &str) -> Option<Self>;
    fn num(&self) -> Option<u32>;                       // 编码用的编号
    fn with_num(self, n: u32) -> Option<Self>;
    fn unit(&self) -> u32;                              // 寄存器单元，用于跨 op / 跨块跟踪
    fn def_unit(&self) -> Option<u32>;                  // 作结果时写入的单元（None：零寄存器）
}
```

- "同一编号不同含义"用不同类型表达（aarch64 `GprSp` 中 31 是 `sp`，`Gpr` 中 31 是 `xzr`）。
- 子寄存器共用一个单元；读的位宽由 **op** 决定。

## 字段

```rust
#[dtype(reg = Gpr)] pub rs1: ValueId,                 // 寄存器 operand：值类型必须是 Gpr
#[dtype]            pub rd:  Gpr,                     // 寄存器结果
                    pub imm: UImm<12>,                // 立即数：任何实现 AsmValue + McBits 的类型
                    pub dest: BlockId,                // successor → 标签 / fixup
#[dtype(reg = Frm, when = rm)] pub frm: Option<ValueId>,  // 隐式 operand，rm 为动态时出现
```

两种格式里都没出现的寄存器字段（如标志位）照样参与寄存器跟踪：operand 经 `read_reg`，结果经 `def_reg`。

## `asmfmt`

元素同 `format`，不加修饰：

| 元素 | 含义 |
| --- | --- |
| `` `add` `` `` `,` `` `` `#` `` `` `[` `` | 字面量；第一个是助记符（→ `MNEMONICS`） |
| `$f` | 交给字段类型读写：寄存器按 `Reg`，立即数 / 符号按 `AsmValue`，successor 写标签 |
| `( .. $f^)?` | 可选组，锚点为 bool / `Option` / 列表字段 |

## `mcfmt`

由高位到低位写一串位段；总宽就是指令宽度（32 或 16，小端存放）。

| 元素 | 含义 |
| --- | --- |
| `0` `1` `100010` | 固定位；同时生成解码用的 `MATCH` |
| `f:n` | 字段 `f` 占 n 位（寄存器取编号） |
| `f[h:l]` / `f[i]` | 字段的位切片；各切片须覆盖连续的 `[l, h]`，未覆盖的低位必须为 0；有符号类型做符号扩展 |
| `{a.x, b.x}:1` | 一位绑定多个量（aarch64 `sf`）：编码时须相等，解码时同时赋值 |
| `@fixup(K)` | 写在最后：字段是块 / 符号时相关位填 0，并登记 fixup `K` |

字段放不进去（越界、低位非 0、虚拟寄存器）是 `PrintError`。有两个 successor 而 `mcfmt` 只写第一个时，第二个是落空目标。

## 示例

```rust
#[mlir::op("aarch64.b",
    format = "$dest (`(` $dest_args^ `:` type($dest_args) `)`)? attr-dict",
    asmfmt = "`b` $dest",
    mcfmt  = "000101 dest[27:2] @fixup(BRANCH26)",
    traits(IsTerminator))]
pub struct B { pub dest: BlockId, pub dest_args: Vec<ValueId> }

#[mlir::op("riscv.fmsub_s",
    format = "$rs1 `,` $rs2 `,` $rs3 (`[` `rm` `=` $rm^ `]`)? (`implicit` `(` $frm^ `)`)? attr-dict `:` type($rs1) `,` type($rs2) `,` type($rs3) (`,` type($frm)^)? `->` type($rd)",
    asmfmt = "`fmsub.s` $rd `,` $rs1 `,` $rs2 `,` $rs3 (`,` $rm^)?",
    mcfmt  = "rs3:5 00 rs2:5 rs1:5 rm:3 rd:5 1000111")]
pub struct FmsubS {
    #[dtype(reg = Fpr)] pub rs1: ValueId,
    #[dtype(reg = Fpr)] pub rs2: ValueId,
    #[dtype(reg = Fpr)] pub rs3: ValueId,
    #[dtype] pub rd: Fpr,
    pub rm: Rm<7>,
    #[dtype(reg = Frm, when = rm)] pub frm: Option<ValueId>,
}
```

## 需要手写的

- 别名（`mov` ↔ `add #0`、`neg`、`cmp`）——写在规范 op 的 `AsmParse` / `AsmPrint` 里。
- 按值选编码（`ldr` 缩放与 `ldur` 不缩放）、压缩指令、随位宽变化的缩放、x86 上带后继块的跳转。共用片段放方言的 trait 或结构体。
  （x86 的编码不用 `mcfmt`，用 Intel 手册里的编码串，由 x86 方言在注册时解析。）

## 指令怎样划分成 op

- 一个 op = 一种语义。只是编码不同的变体合成一个 op，用字段区分。
- 同一种运算的参数做属性（条件码、舍入方式、有无符号）。
- operand / 结果形状不同或语义不同的，分成不同 op。
- 远近跳转是不同的 op；在二者之间切换是 pass 的事。
- ISA 扩展通过**注册**它的 op 来启用——没有特性开关。ISA 的 32 位变体是一个类型参数，
  注册另一套 op（`Riscv<Rv32>`、`Riscv<Rv64>`）。同一条指令的不同宽度是一个带宽度字段的 op，不是四个 op。

## 目标方言

目标方言手写 `Dialect` 实现，以便提供 fixup：

```rust
pub struct MyIsa { ops: OpTable }

impl Dialect for MyIsa {
    const NAMESPACE: &str = "myisa";
    fn ops(&self) -> &OpTable { &self.ops }
    fn ops_mut(&mut self) -> &mut OpTable { &mut self.ops }
    fn fixups(&self) -> Option<Box<dyn Fixups>> { Some(Box::new(MyIsaFixups)) }
}

impl MyIsa {
    pub fn all() -> Self {
        let mut d = MyIsa { ops: OpTable::new() };
        d.register_op::<Add>();  d.register_asm::<Add>();  d.register_mc::<Add>();
        // ...
        d
    }
}
```

### Fixup

```rust
pub const BRANCH: FixupKind = FixupKind(0);
pub const CALL:   FixupKind = FixupKind(1);

pub struct MyIsaFixups;

impl Fixups for MyIsaFixups {
    /// `target` 与 `f.insn` 都是相对输出开头的字节地址；回填 `insn` 并检查范围
    fn apply(&self, f: &Fixup, target: i64, insn: &mut [u8]) -> Result<(), PrintError> { /* ... */ }
    /// 与格式无关的名字；mlirtarget 据此映射重定位类型
    fn name(&self, kind: FixupKind) -> Option<&'static str> {
        match kind { BRANCH => Some("branch"), CALL => Some("call"), _ => None }
    }
}
```

块的 fixup 由格式层在布局后回填；符号的 fixup 交给 `mlirtarget`，由它把 fixup 名字映射成重定位（见[目标与容器](targets.md)）。

## 验证

对同样的输入与 `llvm-mc` 对照：`uno-mc --show-encoding` 对 `llvm-mc --show-encoding`，以及反汇编往返（`字节 → 汇编 → 字节` 必须一致）。
`scripts/mc/compare.py` 在 LLVM 自己的测试集上做这件事。测试里的期望字节取自 `llvm-mc`，不要用我们自己的输出。
