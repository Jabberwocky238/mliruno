//! 汇编 / 压缩指令模式：[`AsmParse`] / [`AsmPrint`]，以及读汇编用的游标 [`AsmCursor`]。
//!
//! 汇编里只写物理寄存器，不写 SSA 值。游标记着"寄存器单元 → 当前值"：op 读一个寄存器时取它的当前值
//! （还没有值时，作为所在块的参数引入，即 live-in）；op 建好后，它的结果成为所写寄存器的新当前值。
//! 寄存器单元的编号由方言决定（例如 aarch64 的 x0..x30 为 0..30）。

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, OpId, Type};

use crate::{At, Dialects, ParseError, PrintError, SsaCfg};

/// 汇编 / 压缩指令模式的解析：从游标读出一条指令（含助记符）。
///
/// 读不了（不是本 op 的写法）时返回错误；调用方会回退游标位置再试别的 op。
pub trait AsmParse<'a> {
    /// 本 op 可能的助记符（含别名）：整段读入时先按助记符查出候选，再逐个试
    const MNEMONICS: &'static [&'static str];

    fn asm_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError>
    where
        Self: Sized;
}

/// 汇编 / 压缩指令模式的打印：一条指令（含助记符，不含换行）。可做成 `dyn`。
///
/// 寄存器未分配、立即数越界等编不出来的情况返回 [`PrintError`]。
pub trait AsmPrint {
    fn asm_print(&self, ctx: &Context, ssa: &SsaCfg<'_>) -> Result<String, PrintError>;
}

/// 汇编 / 压缩指令模式的聚合 trait：同时实现 [`AsmParse`] 与 [`AsmPrint`] 的任意类型。
pub trait Asm<'a>: AsmParse<'a> + AsmPrint {}

impl<'a, T: AsmParse<'a> + AsmPrint> Asm<'a> for T {}

/// 寄存器单元 → 当前值，以及正在读的这条指令要写的寄存器（MC 与汇编两种游标共用）。
#[derive(Debug, Default)]
pub(crate) struct Regs {
    /// 指令落在的块：读到还没有值的寄存器时，在这里加块参数
    block: Option<BlockId>,
    current: BTreeMap<u32, mlircontext::ValueId>,
    /// 本条指令的结果依次写哪些寄存器单元（`None`：该结果不写寄存器，例如写零寄存器）
    defs: Vec<Option<u32>>,
}

impl Regs {
    pub(crate) fn new(block: BlockId) -> Self {
        Self { block: Some(block), ..Self::default() }
    }

    /// 读寄存器单元 `unit`，要求类型为 `ty`：当前值类型相同则用它，否则引入一个新的块参数（live-in）。
    pub(crate) fn read<'a>(&mut self, ssa: &mut SsaCfg<'a>, unit: u32, ty: Type<'a>) -> mlircontext::ValueId {
        if let Some(&v) = self.current.get(&unit)
            && *ssa.value_type(v) == ty
        {
            return v;
        }
        let block = self.block.expect("游标没有目标块");
        let v = ssa.add_arg(block, ty, None);
        self.current.insert(unit, v);
        v
    }

    /// 本条指令的下一个结果写寄存器单元 `unit`
    pub(crate) fn def(&mut self, unit: Option<u32>) {
        self.defs.push(unit);
    }

    /// 开始读一条新指令
    pub(crate) fn begin(&mut self) {
        self.defs.clear();
    }

    /// op 建好后：它的结果成为所写寄存器的当前值
    pub(crate) fn commit(&mut self, ssa: &SsaCfg<'_>, op: OpId) {
        for (i, unit) in self.defs.drain(..).enumerate() {
            if let Some(unit) = unit {
                self.current.insert(unit, ssa.result(op, i));
            }
        }
    }
}

/// 读汇编文本的游标：文本位置 + 寄存器状态。
#[derive(Debug)]
pub struct AsmCursor<'s> {
    src: &'s str,
    pos: usize,
    regs: Regs,
}

impl<'s> AsmCursor<'s> {
    /// 读 `src`，指令落在块 `block`
    pub fn new(src: &'s str, block: BlockId) -> Self {
        Self { src, pos: 0, regs: Regs::new(block) }
    }

    pub fn pos(&self) -> usize {
        self.pos
    }

    /// 回到 `pos`（换一个 op 再试时用），并丢弃本条指令已登记的写寄存器
    pub fn reset(&mut self, pos: usize) {
        self.pos = pos;
        self.regs.begin();
    }

    pub fn err<T>(&self, msg: impl Into<String>) -> Result<T, ParseError> {
        Err(ParseError::new(self.pos, msg))
    }

    fn rest(&self) -> &'s str {
        &self.src[self.pos..]
    }

    /// 跳过行内空白（不跨行）
    pub fn ws(&mut self) {
        let n = self.rest().len() - self.rest().trim_start_matches([' ', '\t']).len();
        self.pos += n;
    }

    /// 跳过空行与 `//` 注释；读到文本末尾返回 `false`
    pub fn next_line(&mut self) -> bool {
        loop {
            self.ws();
            let rest = self.rest();
            if rest.is_empty() {
                return false;
            }
            if rest.starts_with("//") {
                self.pos += rest.find('\n').map_or(rest.len(), |i| i + 1);
            } else if rest.starts_with(['\n', '\r']) {
                self.pos += 1;
            } else {
                return true;
            }
        }
    }

    /// 一条指令读完：后面只能有空白、注释或换行
    pub fn end_line(&mut self) -> Result<(), ParseError> {
        self.ws();
        let rest = self.rest();
        if rest.is_empty() || rest.starts_with(['\n', '\r']) || rest.starts_with("//") {
            Ok(())
        } else {
            self.err("指令末尾有多余内容")
        }
    }

    /// 吃掉 `s`（前面可有空白）
    pub fn eat(&mut self, s: &str) -> bool {
        self.ws();
        if self.rest().starts_with(s) {
            self.pos += s.len();
            true
        } else {
            false
        }
    }

    pub fn expect(&mut self, s: &str) -> Result<(), ParseError> {
        if self.eat(s) { Ok(()) } else { self.err(alloc::format!("应为 `{s}`")) }
    }

    /// 助记符、寄存器名等：`[A-Za-z0-9_.]+`
    pub fn word(&mut self) -> Result<&'s str, ParseError> {
        self.ws();
        let rest = self.rest();
        let n = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.')).unwrap_or(rest.len());
        if n == 0 {
            return self.err("应为名字");
        }
        self.pos += n;
        Ok(&rest[..n])
    }

    /// 立即数 `#16` / `#0x10` / `#-4`
    pub fn imm(&mut self) -> Result<i64, ParseError> {
        self.expect("#")?;
        let neg = self.eat("-");
        let rest = self.rest();
        let (radix, skip) = if rest.starts_with("0x") || rest.starts_with("0X") { (16, 2) } else { (10, 0) };
        let digits = &rest[skip..];
        let n = digits.find(|c: char| !c.is_digit(radix)).unwrap_or(digits.len());
        if n == 0 {
            return self.err("应为数字");
        }
        let v = i64::from_str_radix(&digits[..n], radix).or_else(|_| self.err("立即数超出范围"))?;
        self.pos += skip + n;
        Ok(if neg { -v } else { v })
    }

    /// 立即数 `#16` / `#0xffff000000000000` / `#-1`，按 64 位补码读成 `u64`（负数回绕）
    pub fn imm_u64(&mut self) -> Result<u64, ParseError> {
        self.expect("#")?;
        let neg = self.eat("-");
        let rest = self.rest();
        let (radix, skip) = if rest.starts_with("0x") || rest.starts_with("0X") { (16, 2) } else { (10, 0) };
        let digits = &rest[skip..];
        let n = digits.find(|c: char| !c.is_digit(radix)).unwrap_or(digits.len());
        if n == 0 {
            return self.err("应为数字");
        }
        let v = u64::from_str_radix(&digits[..n], radix).or_else(|_| self.err("立即数超出 64 位"))?;
        self.pos += skip + n;
        Ok(if neg { v.wrapping_neg() } else { v })
    }

    /// 读寄存器单元 `unit`（类型 `ty`）的当前值
    pub fn read_reg<'a>(&mut self, ssa: &mut SsaCfg<'a>, unit: u32, ty: Type<'a>) -> mlircontext::ValueId {
        self.regs.read(ssa, unit, ty)
    }

    /// 本条指令的下一个结果写寄存器单元 `unit`（`None`：不写寄存器）
    pub fn def_reg(&mut self, unit: Option<u32>) {
        self.regs.def(unit);
    }

    /// op 建好后调用：登记它的结果为所写寄存器的当前值
    pub fn commit(&mut self, ssa: &SsaCfg<'_>, op: OpId) {
        self.regs.commit(ssa, op);
    }
}

/// 读方言 `ns` 的一段汇编，逐条建进块 `block` 末尾；读到还没有值的寄存器作为 `block` 的参数引入。
///
/// 每条指令按助记符查出候选 op，逐个试，第一个读得通的为准。
pub fn parse_asm<'a>(dialects: &Dialects, ns: &str, ctx: &Context, ssa: &mut SsaCfg<'a>, block: BlockId, src: &str) -> Result<Vec<OpId>, ParseError> {
    let mut p = AsmCursor::new(src, block);
    let mut ops = Vec::new();
    while p.next_line() {
        let start = p.pos();
        let mnemonic = p.word()?;
        let mut last = None;
        let mut built = None;
        for &kind in dialects.by_mnemonic(ns, mnemonic) {
            p.reset(start);
            let asm = dialects.asm(kind).expect("助记符表只收有汇编读写的 op");
            match asm.parse(ctx, ssa, &mut p) {
                Ok(mut state) => {
                    state.kind = Some(kind);
                    built = Some(ssa.create(alloc::string::String::from(dialects.name_of(kind)), state));
                    break;
                }
                Err(e) => last = Some(e),
            }
        }
        let Some(op) = built else {
            p.reset(start);
            return Err(last.unwrap_or_else(|| ParseError::new(start, alloc::format!("方言 {ns} 没有助记符 `{mnemonic}`"))));
        };
        ssa.insert(op, At::End(block));
        p.commit(ssa, op);
        ops.push(op);
    }
    Ok(ops)
}

/// 块 `block` 打印成汇编，一条一行；op 按注册编号直接取实现。
pub fn print_asm(dialects: &Dialects, ctx: &Context, ssa: &SsaCfg<'_>, block: BlockId) -> Result<String, PrintError> {
    let mut out = String::new();
    for op in ssa.block_ops(block) {
        let o = ssa.op(op);
        let asm = dialects
            .kind_of_op(o)
            .and_then(|k| dialects.asm(k))
            .ok_or_else(|| PrintError::new(alloc::format!("`{}` 没有汇编形式", &**o.name())))?;
        out.push_str(&asm.print(o, ctx, ssa)?);
        out.push('\n');
    }
    Ok(out)
}
