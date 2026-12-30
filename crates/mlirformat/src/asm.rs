//! 汇编 / 压缩指令模式：[`AsmParse`] / [`AsmPrint`]，非寄存器操作数 [`AsmValue`]，以及读汇编用的游标 [`AsmCursor`]。
//!
//! 汇编里只写物理寄存器，不写 SSA 值。游标记着"寄存器单元 → 当前值"：op 读一个寄存器时取它的当前值
//! （还没有值时，作为所在块的参数引入，即 live-in）；op 建好后，它的结果成为所写寄存器的新当前值。
//! 寄存器单元的编号由方言决定（例如 aarch64 的 x0..x30 为 0..30）。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use core::cell::RefCell;
use core::num::ParseIntError;
use alloc::string::String;
use alloc::vec::Vec;

use functable::{Executor, MultiThreadExecutor};
use mlircontext::{At, BlockId, Context, ControlFlowGraph, Fork, OpId, RegionId, StaticSingleAssignment};

use crate::cursor::BYTES_PER_OP;
use crate::dialects::func::FuncOp;
use crate::reg::Flow;
use crate::{Dialects, ParseError, PrintError, Reg};

/// 汇编 / 压缩指令模式的解析：从游标读出一条指令（含助记符）。
///
/// 读不了（不是本 op 的写法）时返回错误；调用方会回退游标位置再试别的 op。
pub trait AsmParse<'a> {
    /// 本 op 可能的助记符（含别名）：整段读入时先按助记符查出候选，再逐个试
    const MNEMONICS: &'static [&'static str];

    fn asm_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError>
    where
        Self: Sized;
}

/// 汇编 / 压缩指令模式的打印：一条指令（含助记符，不含换行）。可做成 `dyn`。
///
/// 寄存器未分配、立即数越界等编不出来的情况返回 [`PrintError`]。
pub trait AsmPrint {
    /// `p` 给出块的标签名；`<ns>.fallthrough` 这类不出现在汇编里的 op 打印成空串。
    fn asm_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError>;
}

/// 汇编 / 压缩指令模式的聚合 trait：同时实现 [`AsmParse`] 与 [`AsmPrint`] 的任意类型。
pub trait Asm<'a>: AsmParse<'a> + AsmPrint {}

impl<'a, T: AsmParse<'a> + AsmPrint> Asm<'a> for T {}

/// 汇编里的一个非寄存器操作数。
pub trait AsmValue: Sized {
    fn asm_print(&self) -> Result<String, PrintError>;

    fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError>;
}

/// 打印汇编时的环境：块的标签名；以及打印中按需生成的指令标签（被引用的 op 前面打印 `.L<前缀><序号>:`）。
#[derive(Debug, Default)]
pub struct AsmPrinter {
    labels: BTreeMap<BlockId, String>,
    /// 被引用的 op → (前缀, 标签名)
    insn_labels: RefCell<BTreeMap<OpId, (&'static str, String)>>,
    /// 各机器方言的模式（[`Dialect::mode`](crate::Dialect::mode)；没记的为 0）
    modes: BTreeMap<&'static str, u32>,
}

impl AsmPrinter {
    /// 没有标签（只打印单条指令时用）
    pub fn new() -> Self {
        Self::default()
    }

    /// 按方言集合 `ds` 的机器模式打印（单条打印时用；整段打印由 [`Dialects::print_asm`] 自己设）
    pub fn with_dialects(ds: &crate::Dialects) -> Self {
        Self { modes: ds.modes().collect(), ..Self::default() }
    }

    /// 方言 `ns` 的机器模式（同一编码在不同模式下写法不同时用，如 x86 的 32 位模式）
    pub fn mode(&self, ns: &str) -> u32 {
        self.modes.get(ns).copied().unwrap_or(0)
    }

    /// 块 `b` 的标签名
    pub fn label(&self, b: BlockId) -> Result<&str, PrintError> {
        self.labels.get(&b).map(String::as_str).ok_or_else(|| PrintError::new("跳转目标不是本段的块"))
    }

    /// 指令 `op` 的标签名（如 RISC-V `%pcrel_lo(.Lpcrel_hi0)` 引用配对的 `auipc`）：第一次要时按前缀编号生成
    /// `.L<prefix><n>`，整段打印时印在 `op` 前面。单条打印时没有地方印标签，照样给名字。
    pub fn insn_label(&self, op: OpId, prefix: &'static str) -> String {
        let mut m = self.insn_labels.borrow_mut();
        if let Some((_, name)) = m.get(&op) {
            return name.clone();
        }
        let n = m.values().filter(|(p, _)| *p == prefix).count();
        let name = format!(".L{prefix}{n}");
        m.insert(op, (prefix, name.clone()));
        name
    }

    /// 往一行汇编里接一个词：`[`、`#`、`(`、`{` 之后与 `,`、`]`、`)`、`}`、`!` 之前不加空格，其余用一个空格隔开
    pub fn push(&self, out: &mut String, tok: &str) {
        // 车道下标 `[k]` 紧贴前面的向量寄存器（`v0.h[3]`、`v2.s[1]`）：前一个词带排列（含 `.`）
        let lane = tok.starts_with('[') && out.rsplit(' ').next().is_some_and(|w| w.contains('.') && !w.ends_with(','));
        // riscv 的 `4(sp)`：`(` 紧贴偏移；逗号后面照旧空一格
        let base = tok.starts_with('(') && !out.ends_with(',');
        let glue = out.is_empty() || lane || base || out.ends_with(['[', '#', '(', '{']) || tok.starts_with([',', ']', ')', '}', '!']);
        if !glue {
            out.push(' ');
        }
        out.push_str(tok);
    }
}

/// 读汇编文本的游标：文本位置 + 寄存器状态。
///
/// 助记符、寄存器名、关键字不分大小写（同 llvm-mc）：[`word`](Self::word) 等在 ASCII 小写副本上读（与原文逐字节对应），
/// 符号名、标签名分大小写，用 [`ident`](Self::ident) 从原文读。
#[derive(Debug)]
pub struct AsmCursor<'s> {
    src: &'s str,
    /// `src` 的 ASCII 小写副本（同长，位置一一对应）
    fold: &'s str,
    pos: usize,
    flow: Flow,
    /// 标签名 → 块；值为 `true` 表示已定义
    labels: BTreeMap<&'s str, (BlockId, bool)>,
    /// 指令标签（在 `%xxx(..)` 里引用的标签，不开块）→ 它所标的 op（还没定义为 `None`）
    insn_labels: BTreeMap<&'s str, Option<OpId>>,
    /// 刚读到、等下一条指令的指令标签
    pending: Option<&'s str>,
    /// 方言的机器模式（[`Dialect::mode`](crate::Dialect::mode)）
    mode: u32,
}

crate::reg::flow_cursor!(AsmCursor);

impl<'s> AsmCursor<'s> {
    /// 读 `src`，指令落在块 `block`
    pub fn new(src: &'s str, block: BlockId) -> Self {
        Self::with_fold(src, src, block)
    }

    /// 同 [`new`](Self::new)，另给 `src` 的 ASCII 小写副本 `fold`（助记符、寄存器名在它上面读）
    pub fn with_fold(src: &'s str, fold: &'s str, block: BlockId) -> Self {
        debug_assert_eq!(src.len(), fold.len());
        Self { src, fold, pos: 0, flow: Flow::new(block, None), labels: BTreeMap::new(), insn_labels: BTreeMap::new(), pending: None, mode: 0 }
    }

    /// 设机器模式
    pub fn set_mode(&mut self, mode: u32) {
        self.mode = mode;
    }

    /// 回到 `pos`（换一个 op 再试时用），并丢弃本条指令已登记的写寄存器
    pub fn reset(&mut self, pos: usize) {
        self.pos = pos;
        self.flow.begin();
    }

    fn rest(&self) -> &'s str {
        &self.fold[self.pos..]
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
        if self.eat(s) { Ok(()) } else { self.err(format!("应为 `{s}`")) }
    }

    /// 带引号的名字（`"al"`，与寄存器同名或含特殊字符的符号）：引号里的原文；不是引号开头时不动、给 `None`
    pub fn quoted(&mut self) -> Option<&'s str> {
        self.ws();
        let rest = self.rest().strip_prefix('"')?;
        let n = rest.find('"')?;
        self.pos += n + 2;
        Some(&rest[..n])
    }

    /// 符号名、标签名：同 [`word`](Self::word)，但取原文（分大小写）
    pub fn ident(&mut self) -> Result<&'s str, ParseError> {
        let n = self.word()?.len();
        Ok(&self.src[self.pos - n..self.pos])
    }

    /// 读一段 `{ … }`（含两边的括号，小写）；不是 `{` 开头时位置不动、返回 `None`
    pub fn braced(&mut self) -> Option<&'s str> {
        self.ws();
        let rest = self.rest();
        if !rest.starts_with('{') {
            return None;
        }
        let n = rest.find('}')? + 1;
        self.pos += n;
        Some(&rest[..n])
    }

    /// 助记符、寄存器名等：`[A-Za-z0-9_.]+`，读成小写（不分大小写）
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

    /// 立即数 `#16` / `#0x10` / `#-4`；`#` 可省（同 LLVM 的 AArch64 汇编读入：`svc 0`）
    pub fn imm(&mut self) -> Result<i64, ParseError> {
        let (neg, v) = self.number("立即数超出范围", i64::from_str_radix)?;
        Ok(if neg { -v } else { v })
    }

    /// 立即数 `#16` / `#0xffff000000000000` / `#-1`，按 64 位补码读成 `u64`（负数回绕）；`#` 可省
    pub fn imm_u64(&mut self) -> Result<u64, ParseError> {
        let (neg, v) = self.number("立即数超出 64 位", u64::from_str_radix)?;
        Ok(if neg { v.wrapping_neg() } else { v })
    }

    /// `#`（可省）、负号（可省）与一个十进制或 `0x` 数，读不成时报 `range`
    fn number<T>(&mut self, range: &str, read: impl Fn(&str, u32) -> Result<T, ParseIntError>) -> Result<(bool, T), ParseError> {
        self.eat("#");
        let neg = self.eat("-");
        let rest = self.rest();
        let (radix, skip) = if rest.starts_with("0x") || rest.starts_with("0X") { (16, 2) } else { (10, 0) };
        let digits = &rest[skip..];
        let n = digits.find(|c: char| !c.is_digit(radix)).unwrap_or(digits.len());
        if n == 0 {
            return self.err("应为数字");
        }
        let v = read(&digits[..n], radix).or_else(|_| self.err(range))?;
        self.pos += skip + n;
        Ok((neg, v))
    }

    /// 跳转目标：读一个标签名，返回它的块（允许先引用后定义）
    pub fn label(&mut self, ssa: &mut StaticSingleAssignment<'_>) -> Result<BlockId, ParseError> {
        let name = self.ident()?;
        if self.insn_labels.contains_key(name) {
            return self.err(format!("`{name}` 是指令标签，不能作跳转目标"));
        }
        Ok(self.labels.entry(name).or_insert_with(|| (ssa.create_block(), false)).0)
    }

    /// 读一个指令标签名，返回它所标的 op（须先定义后引用）
    pub fn insn_label(&mut self) -> Result<OpId, ParseError> {
        let start = self.pos;
        let name = self.ident()?;
        match self.insn_labels.get(name) {
            Some(Some(op)) => Ok(*op),
            Some(None) => Err(ParseError::new(start, format!("指令标签 `{name}` 须先定义后引用"))),
            None => Err(ParseError::new(start, format!("`{name}` 不是指令标签"))),
        }
    }

    /// 找出在 `%xxx(..)` 修饰符里引用的标签名：它们是指令标签
    fn scan_insn_labels(src: &'s str) -> BTreeMap<&'s str, Option<OpId>> {
        let mut m = BTreeMap::new();
        let ident = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '$';
        let mut rest = src;
        while let Some(i) = rest.find('%') {
            rest = &rest[i + 1..];
            let modifier = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '_').len();
            if modifier == 0 || !rest[modifier..].starts_with('(') {
                continue;
            }
            let arg = rest[modifier + 1..].trim_start();
            let n = arg.len() - arg.trim_start_matches(ident).len();
            if n > 0 {
                m.insert(&arg[..n], None);
            }
        }
        m
    }

    /// 落空目标：布局上的下一块
    pub fn next_block(&mut self, ssa: &mut StaticSingleAssignment<'_>) -> BlockId {
        self.flow.next_block(ssa)
    }

    /// 本行是标签定义 `name:` 时读掉它并返回名字
    fn label_def(&mut self) -> Option<&'s str> {
        let start = self.pos;
        if let Ok(name) = self.ident()
            && self.rest().starts_with(':')
        {
            self.pos += 1;
            return Some(name);
        }
        self.pos = start;
        None
    }

    /// 读一个整数（十进制或 `0x`，可带 `-`），不含前面的 `#`
    pub fn int(&mut self) -> Result<i128, ParseError> {
        // 同 llvm-mc，可带正号：`+4`
        let neg = self.eat("-");
        if !neg {
            self.eat("+");
        }
        let w = self.word()?;
        let v = match w.strip_prefix("0x").or_else(|| w.strip_prefix("0X")) {
            Some(h) => i128::from_str_radix(h, 16),
            None => w.parse::<i128>(),
        };
        let v = v.or_else(|_| self.err(format!("`{w}` 不是整数")))?;
        Ok(if neg { -v } else { v })
    }

    /// 读一个寄存器名
    pub fn reg<R: Reg>(&mut self) -> Result<R, ParseError> {
        // 寄存器列表 `{v1.16b, v2.16b}`（元组）整段交给寄存器类型认
        let w = match self.braced() {
            Some(w) => w,
            None => self.word()?,
        };
        R::from_asm(w).map_or_else(|| self.err(format!("寄存器 `{w}` 无效")), Ok)
    }

    /// 读一个完整的字面量：标识符类的要整词相同，标点按前缀；读不到时位置不动
    pub fn lit(&mut self, lit: &str) -> bool {
        if !lit.starts_with(|c: char| c.is_ascii_alphabetic()) {
            return self.eat(lit);
        }
        let at = self.pos();
        if self.word().is_ok_and(|w| w == lit) {
            return true;
        }
        self.reset(at);
        false
    }

    /// 同 [`AsmCursor::lit`]，读不到时报错
    pub fn expect_lit(&mut self, lit: &str) -> Result<(), ParseError> {
        if self.lit(lit) { Ok(()) } else { self.err(format!("应为 `{lit}`")) }
    }
}

impl Dialects {
    /// 读方言 `ns` 的一段汇编，建进 region `region`（没有块时先建入口块）；标签 `name:` 开始新块（SPEC 6.9）。
    ///
    /// 每条指令按助记符查出候选 op，逐个试，第一个读得通的为准。块内先用后定义的寄存器成为块参数，
    /// 读完后沿各条边传播并填进跳转 op 的 successor operand。
    pub fn parse_asm(&self, ns: &str, ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, region: RegionId, src: &str) -> Result<Vec<OpId>, ParseError> {
        let entry = match ssa.region(region).blocks().first() {
            Some(&b) => b,
            None => ssa.region_mut(region).add_block(),
        };
        let insn_labels = AsmCursor::scan_insn_labels(src);
        let fold = src.to_ascii_lowercase();
        let mut p = AsmCursor { src, fold: &fold, pos: 0, flow: Flow::new(entry, Some(region)), labels: BTreeMap::new(), insn_labels, pending: None, mode: self.mode(ns) };
        let mut ops = Vec::new();
        while p.next_line() {
            let start = p.pos();
            if let Some(name) = p.label_def() {
                if let Some(slot) = p.insn_labels.get(name) {
                    if slot.is_some() || p.pending.is_some() {
                        return Err(ParseError::new(start, format!("指令标签 `{name}` 重复定义或后面没有指令")));
                    }
                    p.pending = Some(name);
                    continue;
                }
                if p.pending.is_some() {
                    return Err(ParseError::new(start, "指令标签后面没有指令"));
                }
                let (b, defined) = p.labels.entry(name).or_insert_with(|| (ssa.create_block(), false));
                if *defined {
                    return Err(ParseError::new(start, format!("标签 `{name}` 重复定义")));
                }
                let b = *b;
                let b = p.flow.enter(ssa, self, ns, b).map_err(|e| ParseError::new(start, e))?;
                p.labels.insert(name, (b, true));
                continue;
            }
            p.flow.before_op(ssa, self, ns).map_err(|e| ParseError::new(start, e))?;
            // 伪前缀（x86 的 `{vex}` / `{evex}`）：查助记符表时跳过，由 op 自己读
            if p.eat("{") {
                p.word()?;
                p.expect("}")?;
            }
            let mnemonic = p.word()?;
            let mut last = None;
            let mut built = None;
            for &kind in self.by_mnemonic(ns, mnemonic) {
                p.reset(start);
                let asm = self.asm(kind).expect("助记符表只收有汇编读写的 op");
                match (asm.parse)(ctx, ssa, &mut p) {
                    Ok(mut state) => {
                        self.stamp_as(ssa.ctx(), &mut state, Some(kind));
                        built = Some(ssa.create(state));
                        break;
                    }
                    Err(e) => last = Some(e),
                }
            }
            let Some(op) = built else {
                p.reset(start);
                return Err(last.unwrap_or_else(|| ParseError::new(start, format!("方言 {ns} 没有助记符 `{mnemonic}`"))));
            };
            ssa.op_mut(op).insert(At::End(p.flow.block()));
            p.commit(ssa, op);
            if let Some(name) = p.pending.take() {
                p.insn_labels.insert(name, Some(op));
            }
            ops.push(op);
        }
        if p.pending.is_some() {
            return Err(ParseError::new(p.pos, "指令标签后面没有指令"));
        }
        if let Some((name, _)) = p.labels.iter().find(|(_, (_, d))| !d) {
            return Err(ParseError::new(p.pos, format!("标签 `{name}` 没有定义")));
        }
        let end = p.pos;
        p.flow.finish(ssa, end)?;
        Ok(ops)
    }
}

/// 汇编文件里的一个函数：名字、函数体在文件里的起止
struct AsmFunc<'s> {
    name: &'s str,
    from: usize,
    to: usize,
}

/// 去掉行注释（`comments` 里任一个起头）和两头的空白
fn code<'s>(line: &'s str, comments: &[&str]) -> &'s str {
    comments.iter().fold(line, |l, c| l.find(c).map_or(l, |i| &l[..i])).trim()
}

/// 一行（已去注释）是伪指令时，去掉开头的 `.`；`.L` 一类标签不是
fn directive(line: &str) -> Option<&str> {
    line.strip_prefix('.').filter(|_| !line.ends_with(':'))
}

impl Dialects {
    /// 读方言 `ns` 的一整个汇编文件：不以 `.L` 开头的标签开始一个函数，各成一个 `func.func`（`.globl` 的公开，其余 private），
    /// 函数体照 [`parse_asm`](Self::parse_asm) 读。只认代码段的伪指令；`comments` 是行注释的各种起头。`ctx` 要先经
    /// [`declare`](Self::declare) 登记。
    ///
    /// 函数之间互不相干：分成若干批，各批读进一个 fork 出的 IR，再按次序并回来
    pub fn parse_asm_file(&self, ns: &str, comments: &[&str], ctx: &Context, src: &str, exec: &MultiThreadExecutor) -> Result<ControlFlowGraph, ParseError> {
        let (funcs, globals) = Self::scan_asm(src, comments)?;
        let mut cfg = ControlFlowGraph::new(ctx);
        // 每批的字数差不多
        let share = src.len() / (exec.threads() * 4) + 1;
        let batches: Vec<&[AsmFunc<'_>]> = funcs.chunk_by(|a, b| a.from / share == b.from / share).collect();
        let mut outs: Vec<Result<ControlFlowGraph, ParseError>> = batches.iter().map(|_| Ok(cfg.fork())).collect();
        exec.scope(|s| {
            for (funcs, out) in batches.into_iter().zip(&mut outs) {
                let globals = &globals;
                s.execute(
                    move || {
                        if let Ok(fork) = out
                            && let Err(e) = self.read_funcs(ns, comments, ctx, src, funcs, globals, fork)
                        {
                            *out = Err(e);
                        }
                    },
                    None,
                );
            }
        });
        let top = cfg.top();
        for out in outs {
            cfg.absorb(out?, top);
        }
        Ok(cfg)
    }

    /// 找出文件里的各个函数，与 `.globl` 的名字
    fn scan_asm<'s>(src: &'s str, comments: &[&str]) -> Result<(Vec<AsmFunc<'s>>, BTreeSet<&'s str>), ParseError> {
        let mut funcs: Vec<AsmFunc<'s>> = Vec::new();
        let mut globals = BTreeSet::new();
        let mut next = 0;
        for line in src.split_inclusive('\n') {
            let at = next;
            next += line.len();
            let inside = !funcs.is_empty();
            // 函数里的普通指令占绝大多数，不必细看
            if inside && !line.contains(':') && !line.trim_start().starts_with('.') {
                continue;
            }
            let line = code(line, comments);
            if let Some(d) = directive(line) {
                let (name, arg) = d.split_once(char::is_whitespace).unwrap_or((d, ""));
                match name {
                    "globl" | "global" => globals.extend(arg.split(',').map(str::trim)),
                    "text" | "type" | "size" | "p2align" | "align" | "balign" | "file" | "ident" | "option" | "attribute" | "cfi_startproc" | "cfi_endproc" | "addrsig" => {}
                    "section" if arg.trim_start().starts_with(".text") => {}
                    _ => return Err(ParseError::new(at, format!("暂不支持伪指令 `.{name}`（数据请写成 .mlir 的 memref.global）"))),
                }
            } else if let Some(name) = line.strip_suffix(':').filter(|l| !l.starts_with(".L") && !l.contains(char::is_whitespace)) {
                if let Some(f) = funcs.last_mut() {
                    f.to = at;
                }
                funcs.push(AsmFunc { name, from: next, to: src.len() });
            } else if !line.is_empty() && !inside {
                return Err(ParseError::new(at, "指令不在任何函数（标签）之下"));
            }
        }
        Ok((funcs, globals))
    }

    /// 把 `funcs` 依次读进 `cfg` 的顶块
    #[allow(clippy::too_many_arguments)]
    fn read_funcs(&self, ns: &str, comments: &[&str], ctx: &Context, src: &str, funcs: &[AsmFunc<'_>], globals: &BTreeSet<&str>, cfg: &mut ControlFlowGraph) -> Result<(), ParseError> {
        cfg.reserve(funcs.iter().map(|f| f.to - f.from).sum::<usize>() / BYTES_PER_OP);
        let mut ssa = StaticSingleAssignment::new(cfg);
        let top = ssa.cfg().top();
        let mut body = String::new();
        for f in funcs {
            // 注释、伪指令换成一样长的空白，报错的位置仍是文件里的
            body.clear();
            for line in src[f.from..f.to].split_inclusive('\n') {
                let text = code(line, comments);
                let keep = if directive(text).is_some() { 0 } else { line.len() - line.trim_start().len() + text.len() };
                let end = line.trim_end_matches(['\n', '\r']).len();
                body.push_str(&line[..keep.min(end)]);
                body.extend(core::iter::repeat_n(' ', end.saturating_sub(keep)));
                body.push_str(&line[end..]);
            }
            let func = FuncOp { sym_name: f.name.into(), sym_visibility: (!globals.contains(f.name)).then(|| "private".into()), ..FuncOp::default() };
            let op = self.create_op(&mut ssa, &func, At::End(top));
            let region = ssa.op(op).regions()[0];
            self.parse_asm(ns, ctx, &mut ssa, region, &body).map_err(|e| ParseError::new(f.from + e.offset(), format!("函数 {}：{}", f.name, e.message())))?;
        }
        Ok(())
    }
}

impl Dialects {
    /// region `region` 打印成汇编，一条一行；入口块之外的块前面打印标签 `.LBB<序号>:`。
    pub fn print_asm(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, region: RegionId) -> Result<String, PrintError> {
        let blocks = ssa.region(region).blocks();
        let mut printer = AsmPrinter::with_dialects(self);
        for (i, &b) in blocks.iter().enumerate().skip(1) {
            printer.labels.insert(b, format!(".LBB{i}"));
        }
        // 先逐行打印（打印中可能要指令标签，引用可在被引用的 op 之前），再拼上标签
        let mut lines: Vec<(Option<BlockId>, Option<OpId>, String)> = Vec::new();
        for (i, &b) in blocks.iter().enumerate() {
            let mut head = (i > 0).then_some(b);
            for op in ssa.block(b).ops() {
                let o = ssa.op(op).data();
                let kind = self.kind_of_op(ssa.ctx(), o);
                let asm = kind.and_then(|k| self.asm(k)).ok_or_else(|| PrintError::new(format!("`{}` 没有汇编形式", ssa.op(op).name())))?;
                lines.push((head.take(), Some(op), (asm.print)(o, ctx, ssa, &printer)?));
            }
            if let Some(b) = head {
                lines.push((Some(b), None, String::new()));
            }
        }
        let insn_labels = printer.insn_labels.take();
        if insn_labels.keys().any(|op| !lines.iter().any(|(_, o, l)| *o == Some(*op) && !l.is_empty())) {
            return Err(PrintError::new("指令标签指向的 op 不在本段"));
        }
        let mut out = String::new();
        for (head, op, line) in lines {
            if let Some(b) = head {
                out.push_str(printer.label(b)?);
                out.push_str(":\n");
            }
            if line.is_empty() {
                continue;
            }
            if let Some((_, name)) = op.and_then(|op| insn_labels.get(&op)) {
                out.push_str(name);
                out.push_str(":\n");
            }
            out.push_str(&line);
            out.push('\n');
        }
        Ok(out)
    }
}
