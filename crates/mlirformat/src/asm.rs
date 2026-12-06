//! 汇编 / 压缩指令模式：[`AsmParse`] / [`AsmPrint`]，以及读汇编用的游标 [`AsmCursor`]。
//!
//! 汇编里只写物理寄存器，不写 SSA 值。游标记着"寄存器单元 → 当前值"：op 读一个寄存器时取它的当前值
//! （还没有值时，作为所在块的参数引入，即 live-in）；op 建好后，它的结果成为所写寄存器的新当前值。
//! 寄存器单元的编号由方言决定（例如 aarch64 的 x0..x30 为 0..30）。

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, OpId, RegionId, Type};

use crate::flow::Flow;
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
    /// `p` 给出块的标签名；`<ns>.fallthrough` 这类不出现在汇编里的 op 打印成空串。
    fn asm_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError>;
}

/// 汇编 / 压缩指令模式的聚合 trait：同时实现 [`AsmParse`] 与 [`AsmPrint`] 的任意类型。
pub trait Asm<'a>: AsmParse<'a> + AsmPrint {}

impl<'a, T: AsmParse<'a> + AsmPrint> Asm<'a> for T {}

/// 打印汇编时的环境：块的标签名。
#[derive(Debug, Default)]
pub struct AsmPrinter {
    labels: BTreeMap<BlockId, String>,
}

impl AsmPrinter {
    /// 没有标签（只打印单条指令时用）
    pub fn new() -> Self {
        Self::default()
    }

    /// 块 `b` 的标签名
    pub fn label(&self, b: BlockId) -> Result<&str, PrintError> {
        self.labels.get(&b).map(String::as_str).ok_or_else(|| PrintError::new("跳转目标不是本段的块"))
    }
}

/// 读汇编文本的游标：文本位置 + 寄存器状态。
#[derive(Debug)]
pub struct AsmCursor<'s> {
    src: &'s str,
    pos: usize,
    flow: Flow,
    /// 标签名 → 块；值为 `true` 表示已定义
    labels: BTreeMap<&'s str, (BlockId, bool)>,
}

impl<'s> AsmCursor<'s> {
    /// 读 `src`，指令落在块 `block`
    pub fn new(src: &'s str, block: BlockId) -> Self {
        Self { src, pos: 0, flow: Flow::new(block, None), labels: BTreeMap::new() }
    }

    pub fn pos(&self) -> usize {
        self.pos
    }

    /// 回到 `pos`（换一个 op 再试时用），并丢弃本条指令已登记的写寄存器
    pub fn reset(&mut self, pos: usize) {
        self.pos = pos;
        self.flow.begin();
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
        self.flow.read(ssa, unit, ty)
    }

    /// 本条指令的下一个结果写寄存器单元 `unit`（`None`：不写寄存器）
    pub fn def_reg(&mut self, unit: Option<u32>) {
        self.flow.def(unit);
    }

    /// op 建好后调用：登记它的结果为所写寄存器的当前值
    pub fn commit(&mut self, ssa: &SsaCfg<'_>, op: OpId) {
        self.flow.commit(ssa, op);
    }

    /// 跳转目标：读一个标签名，返回它的块（允许先引用后定义）
    pub fn label(&mut self, ssa: &mut SsaCfg<'_>) -> Result<BlockId, ParseError> {
        let name = self.word()?;
        Ok(self.labels.entry(name).or_insert_with(|| (ssa.create_block(), false)).0)
    }

    /// 落空目标：布局上的下一块
    pub fn next_block(&mut self, ssa: &mut SsaCfg<'_>) -> BlockId {
        self.flow.next_block(ssa)
    }

    /// 本行是标签定义 `name:` 时读掉它并返回名字
    fn label_def(&mut self) -> Option<&'s str> {
        let start = self.pos;
        if let Ok(name) = self.word()
            && self.rest().starts_with(':')
        {
            self.pos += 1;
            return Some(name);
        }
        self.pos = start;
        None
    }
}

/// 读方言 `ns` 的一段汇编，建进 region `region`（没有块时先建入口块）；标签 `name:` 开始新块（SPEC 6.9）。
///
/// 每条指令按助记符查出候选 op，逐个试，第一个读得通的为准。块内先用后定义的寄存器成为块参数，
/// 读完后沿各条边传播并填进跳转 op 的 successor operand。
pub fn parse_asm<'a>(dialects: &Dialects, ns: &str, ctx: &Context, ssa: &mut SsaCfg<'a>, region: RegionId, src: &str) -> Result<Vec<OpId>, ParseError> {
    let entry = match ssa.blocks(region).first() {
        Some(&b) => b,
        None => ssa.add_block(region),
    };
    let mut p = AsmCursor { src, pos: 0, flow: Flow::new(entry, Some(region)), labels: BTreeMap::new() };
    let mut ops = Vec::new();
    while p.next_line() {
        let start = p.pos();
        if let Some(name) = p.label_def() {
            let (b, defined) = p.labels.entry(name).or_insert_with(|| (ssa.create_block(), false));
            if *defined {
                return Err(ParseError::new(start, alloc::format!("标签 `{name}` 重复定义")));
            }
            let b = *b;
            let b = p.flow.enter(ssa, dialects, ns, b).map_err(|e| ParseError::new(start, e))?;
            p.labels.insert(name, (b, true));
            continue;
        }
        p.flow.before_op(ssa, dialects, ns).map_err(|e| ParseError::new(start, e))?;
        let mnemonic = p.word()?;
        let mut last = None;
        let mut built = None;
        for &kind in dialects.by_mnemonic(ns, mnemonic) {
            p.reset(start);
            let asm = dialects.asm(kind).expect("助记符表只收有汇编读写的 op");
            match asm.parse(ctx, ssa, &mut p) {
                Ok(mut state) => {
                    state.kind = Some(kind);
                    built = Some(ssa.create(String::from(dialects.name_of(kind)), state));
                    break;
                }
                Err(e) => last = Some(e),
            }
        }
        let Some(op) = built else {
            p.reset(start);
            return Err(last.unwrap_or_else(|| ParseError::new(start, alloc::format!("方言 {ns} 没有助记符 `{mnemonic}`"))));
        };
        ssa.insert(op, At::End(p.flow.block()));
        p.commit(ssa, op);
        ops.push(op);
    }
    if let Some((name, _)) = p.labels.iter().find(|(_, (_, d))| !d) {
        return Err(ParseError::new(p.pos, alloc::format!("标签 `{name}` 没有定义")));
    }
    let end = p.pos;
    p.flow.finish(ssa, end)?;
    Ok(ops)
}

/// region `region` 打印成汇编，一条一行；入口块之外的块前面打印标签 `.LBB<序号>:`。
pub fn print_asm(dialects: &Dialects, ctx: &Context, ssa: &SsaCfg<'_>, region: RegionId) -> Result<String, PrintError> {
    let blocks = ssa.blocks(region);
    let mut printer = AsmPrinter::new();
    for (i, &b) in blocks.iter().enumerate().skip(1) {
        printer.labels.insert(b, alloc::format!(".LBB{i}"));
    }
    let mut out = String::new();
    for (i, &b) in blocks.iter().enumerate() {
        if i > 0 {
            out.push_str(printer.label(b)?);
            out.push_str(":\n");
        }
        for op in ssa.block_ops(b) {
            let o = ssa.op(op);
            let asm = dialects
                .kind_of_op(o)
                .and_then(|k| dialects.asm(k))
                .ok_or_else(|| PrintError::new(alloc::format!("`{}` 没有汇编形式", &**o.name())))?;
            let line = asm.print(o, ctx, ssa, &printer)?;
            if !line.is_empty() {
                out.push_str(&line);
                out.push('\n');
            }
        }
    }
    Ok(out)
}
