//! 链接脚本（GNU ld / lld 的子集，自 riscvc 移植）：`ENTRY`、顶层与节内的符号赋值、`. =`、
//! `SECTIONS { 名字 [地址] [(NOLOAD)] : [AT(…)] [ALIGN(…)] { 输入描述 … } [> 区域] [AT> 区域] [:段 …] }`、`KEEP`、通配、
//! `/DISCARD/`、`PROVIDE`、`MEMORY { 名字 [(属性)] : ORIGIN = …, LENGTH = … }`、`PHDRS { 名字 类型 [FILEHDR] [PHDRS] [AT(…)] [FLAGS(…)] ; }`。
use std::string::String;

use crate::TargetError as Error;

const SHF_WRITE: u64 = 0x1;
const SHF_ALLOC: u64 = 0x2;
const SHF_EXECINSTR: u64 = 0x4;

/// 运算符（二元运算与复合赋值）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Op {
    Set,
    AddSet,
    SubSet,
    MulSet,
    DivSet,
    ShlSet,
    ShrSet,
    AndSet,
    OrSet,
    Mul,
    Div,
    Rem,
    Add,
    Sub,
    Shl,
    Shr,
    Lt,
    Gt,
    Le,
    Ge,
    Eq,
    Ne,
    And,
    Or,
    LAnd,
    LOr,
}

/// 多字符运算符的拼写（先长后短）。
const OPS: &[(&str, Op)] = &[
    ("<<=", Op::ShlSet),
    (">>=", Op::ShrSet),
    ("+=", Op::AddSet),
    ("-=", Op::SubSet),
    ("*=", Op::MulSet),
    ("/=", Op::DivSet),
    ("&=", Op::AndSet),
    ("|=", Op::OrSet),
    ("<<", Op::Shl),
    (">>", Op::Shr),
    ("==", Op::Eq),
    ("!=", Op::Ne),
    ("<=", Op::Le),
    (">=", Op::Ge),
    ("&&", Op::LAnd),
    ("||", Op::LOr),
];

impl Op {
    /// 复合赋值 ⇒ 对应的二元运算（`=` ⇒ None）。
    #[must_use]
    pub(super) const fn compound(self) -> Option<Self> {
        Some(match self {
            Self::AddSet => Self::Add,
            Self::SubSet => Self::Sub,
            Self::MulSet => Self::Mul,
            Self::DivSet => Self::Div,
            Self::ShlSet => Self::Shl,
            Self::ShrSet => Self::Shr,
            Self::AndSet => Self::And,
            Self::OrSet => Self::Or,
            _ => return None,
        })
    }

    const fn is_assign(self) -> bool {
        matches!(self, Self::Set) || self.compound().is_some()
    }

    /// 两个数。
    pub(super) fn apply(self, a: u64, b: u64) -> Result<u64, Error> {
        Ok(match self {
            Self::Mul => a.wrapping_mul(b),
            Self::Div => a.checked_div(b).ok_or_else(|| Error::new("除以零"))?,
            Self::Rem => a.checked_rem(b).ok_or_else(|| Error::new("除以零"))?,
            Self::Add => a.wrapping_add(b),
            Self::Sub => a.wrapping_sub(b),
            Self::Shl => a << (b & 63),
            Self::Shr => a >> (b & 63),
            Self::Lt => u64::from(a < b),
            Self::Gt => u64::from(a > b),
            Self::Le => u64::from(a <= b),
            Self::Ge => u64::from(a >= b),
            Self::Eq => u64::from(a == b),
            Self::Ne => u64::from(a != b),
            Self::And => a & b,
            Self::Or => a | b,
            Self::LAnd => u64::from(a != 0 && b != 0),
            Self::LOr => u64::from(a != 0 || b != 0),
            _ => return Err(Error::new(format!("{self:?} 不是二元运算"))),
        })
    }
}

/// `ADDR` / `SIZEOF` / `LOADADDR` / `ALIGNOF`（参数是输出节），`ORIGIN` / `LENGTH`（参数是 `MEMORY` 区域）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Of {
    Addr,
    Sizeof,
    Loadaddr,
    Alignof,
    Origin,
    Length,
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Word(String),
    Num(u64),
    Punct(char),
    Op(Op),
}

/// 表达式。
#[derive(Clone, Debug)]
pub(super) enum LExpr {
    Num(u64),
    Sym(String),
    Dot,
    Neg(Box<LExpr>),
    Not(Box<LExpr>),
    Bin(Op, Box<LExpr>, Box<LExpr>),
    Cond(Box<LExpr>, Box<LExpr>, Box<LExpr>),
    /// `ALIGN(a)` = 把 `.` 对齐；`ALIGN(e, a)`。
    Align(Box<LExpr>, Option<Box<LExpr>>),
    /// `ADDR(节)` / `SIZEOF(节)` / `LOADADDR(节)` / `ALIGNOF(节)`。
    Of(Of, String),
    Defined(String),
    Max(Box<LExpr>, Box<LExpr>),
    Min(Box<LExpr>, Box<LExpr>),
    /// `SIZEOF_HEADERS`：文件头与程序头的字节数（同 lld，按要建的程序头个数算）
    SizeofHeaders,
    /// `CONSTANT(MAXPAGESIZE)`：架构的最大页大小（`COMMONPAGESIZE` 同 lld 恒为 4KiB）
    PageSize,
}

/// 赋值：`名字 = e`、`名字 += e`、`PROVIDE(名字 = e)`。
#[derive(Clone, Debug)]
pub(super) struct Assign {
    pub(super) name: String,
    pub(super) op: Op,
    pub(super) value: LExpr,
    pub(super) provide: bool,
}

/// 输入节描述：`[KEEP(] 文件模式(节模式 …) [)]`（不做节的回收，`KEEP` 认了不记）。
#[derive(Clone, Debug)]
pub(super) struct Input {
    pub(super) file: String,
    pub(super) sections: Vec<String>,
}

#[derive(Clone, Debug)]
pub(super) enum Item {
    Input(Input),
    Assign(Assign),
    /// `BYTE` / `SHORT` / `LONG` / `QUAD`。
    Data(u8, LExpr),
}

#[derive(Clone, Debug)]
pub(super) struct OutSec {
    pub(super) name: String,
    pub(super) addr: Option<LExpr>,
    pub(super) lma: Option<LExpr>,
    pub(super) align: Option<LExpr>,
    pub(super) noload: bool,
    pub(super) items: Vec<Item>,
    /// `= 填充`（认了不用）。
    pub(super) fill: Option<LExpr>,
    /// `> 区域`：地址所在的 `MEMORY` 区域。
    pub(super) region: Option<String>,
    /// `AT> 区域`：装载地址所在的区域。
    pub(super) lma_region: Option<String>,
    /// `:段`：放进 `PHDRS` 里的哪些段。
    pub(super) phdrs: Vec<String>,
}

/// `MEMORY` 里的一个区域；属性同 lld 的 `MemoryRegion`：`flags` / `inv_flags` 是要有 / 要没有的节标志（满足其一即可），
/// `neg_flags` / `neg_inv_flags` 是 `!` 后面的（满足其一就不行）。
#[derive(Clone, Debug)]
pub(super) struct Region {
    pub(super) name: String,
    pub(super) origin: LExpr,
    pub(super) length: LExpr,
    pub(super) flags: u64,
    pub(super) inv_flags: u64,
    pub(super) neg_flags: u64,
    pub(super) neg_inv_flags: u64,
}

impl Region {
    /// 没有指定区域的输出节能不能按标志放进来（lld 的 `compatibleWith`）。
    pub(super) fn compatible(&self, flags: u64) -> bool {
        if flags & self.neg_flags != 0 || !flags & self.neg_inv_flags != 0 {
            return false;
        }
        flags & self.flags != 0 || !flags & self.inv_flags != 0
    }
}

/// `PHDRS` 里的一个段。
#[derive(Clone, Debug)]
pub(super) struct Phdr {
    pub(super) name: String,
    /// `p_type`
    pub(super) kind: u32,
    /// `FILEHDR` / `PHDRS`：文件头 / 程序头放进这个段
    pub(super) filehdr: bool,
    pub(super) headers: bool,
    /// `AT(…)`：`p_paddr`
    pub(super) at: Option<LExpr>,
    /// `FLAGS(…)`：`p_flags`（没给就是 `PF_R` 加上各节的权限）
    pub(super) flags: Option<LExpr>,
}

#[derive(Clone, Debug)]
pub(super) enum Cmd {
    Assign(Assign),
    Section(OutSec),
}

#[derive(Clone, Debug, Default)]
pub(super) struct Script {
    pub(super) entry: Option<LExpr>,
    /// 顶层命令与 `SECTIONS` 里的命令，按出现次序。`sections` 标记有没有 `SECTIONS` 块。
    pub(super) cmds: Vec<Cmd>,
    pub(super) sections: bool,
    /// `MEMORY` 区域，按声明次序（`REGION_ALIAS` 的别名指向同一个下标）。
    pub(super) regions: Vec<Region>,
    pub(super) aliases: Vec<(String, usize)>,
    /// `PHDRS`：给了就只输出这些段。
    pub(super) phdrs: Vec<Phdr>,
}

impl Script {
    /// 名叫 `name` 的区域（含别名）的下标。
    pub(super) fn region(&self, name: &str) -> Option<usize> {
        self.regions.iter().position(|r| r.name == name).or_else(|| self.aliases.iter().find(|a| a.0 == name).map(|a| a.1))
    }
}

/// 记号流。
struct P {
    toks: Vec<Tok>,
    at: usize,
}


impl TryFrom<&str> for Script {
    type Error = Error;

    fn try_from(text: &str) -> Result<Self, Error> {
        let mut p = P { toks: P::lex(text)?, at: 0 };
        let mut script = Self::default();
        while let Some(t) = p.peek() {
            match t {
                Tok::Word(w) if w == "ENTRY" => {
                    p.next();
                    p.expect('(')?;
                    script.entry = Some(p.expr()?);
                    p.expect(')')?;
                }
                Tok::Word(w) if w == "SECTIONS" => {
                    p.next();
                    script.sections = true;
                    p.expect('{')?;
                    while !p.eat('}') {
                        if let Some(a) = p.assign()? {
                            script.cmds.push(Cmd::Assign(a));
                        } else {
                            script.cmds.push(Cmd::Section(p.out_section()?));
                        }
                    }
                }
                Tok::Word(w) if w == "MEMORY" => {
                    p.next();
                    p.expect('{')?;
                    while !p.eat('}') {
                        let r = p.region()?;
                        if script.region(&r.name).is_some() {
                            return Err(Error::new(format!("MEMORY 区域 `{}` 重复定义", r.name)));
                        }
                        script.regions.push(r);
                    }
                }
                Tok::Word(w) if w == "REGION_ALIAS" => {
                    p.next();
                    p.expect('(')?;
                    let alias = p.word()?;
                    p.expect(',')?;
                    let name = p.word()?;
                    p.expect(')')?;
                    if script.region(&alias).is_some() {
                        return Err(Error::new(format!("MEMORY 区域 `{alias}` 重复定义")));
                    }
                    let to = script.region(&name).ok_or_else(|| Error::new(format!("REGION_ALIAS：没有 MEMORY 区域 `{name}`")))?;
                    script.aliases.push((alias, to));
                }
                Tok::Word(w) if w == "PHDRS" => {
                    p.next();
                    p.expect('{')?;
                    while !p.eat('}') {
                        script.phdrs.push(p.phdr()?);
                    }
                }
                Tok::Word(w) if matches!(w.as_str(), "OUTPUT_ARCH" | "OUTPUT_FORMAT" | "SEARCH_DIR" | "TARGET" | "INPUT" | "GROUP" | "OUTPUT") => {
                    // 只影响格式 / 搜索的：跳过括号里的
                    p.next();
                    p.skip_parens()?;
                }
                Tok::Punct(';') => {
                    p.next();
                }
                _ => match p.assign()? {
                    Some(a) => script.cmds.push(Cmd::Assign(a)),
                    None => return Err(Error::new(format!("不认识的命令 {:?}", p.peek()))),
                },
            }
        }
        Ok(script)
    }
}

impl P {
    fn lex(text: &str) -> Result<Vec<Tok>, Error> {
        let b = text.as_bytes();
        let mut out = Vec::new();
        let mut i = 0;
        let word = |c: u8| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.' | b'$' | b'*' | b'?' | b'/' | b'-' | b'[' | b']' | b'\\' | b'^' | b'~' | b'!' | b'@' | b'+' | b':' | b'=');
        while i < b.len() {
            let c = b[i];
            if c.is_ascii_whitespace() {
                i += 1;
            } else if b[i..].starts_with(b"/*") {
                i += b[i..].windows(2).position(|w| w == b"*/").map_or(b.len() - i, |p| p + 2);
            } else if c == b'#' || b[i..].starts_with(b"//") {
                i += b[i..].iter().position(|&c| c == b'\n').unwrap_or(b.len() - i);
            } else if c.is_ascii_digit() {
                let start = i;
                while i < b.len() && b[i].is_ascii_alphanumeric() {
                    i += 1;
                }
                let t = &text[start..i];
                let (t, mul) = match t.as_bytes().last() {
                    Some(b'K' | b'k') => (&t[..t.len() - 1], 1024),
                    Some(b'M' | b'm') => (&t[..t.len() - 1], 1 << 20),
                    _ => (t, 1),
                };
                let v = if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
                    u64::from_str_radix(h, 16)
                } else if let Some(h) = t.strip_suffix(['h', 'H']) {
                    u64::from_str_radix(h, 16)
                } else {
                    t.parse()
                }
                .map_err(|_| Error::new(format!("数 `{t}`")))?;
                out.push(Tok::Num(v * mul));
            } else if let Some((spelling, op)) = OPS.iter().find(|(sp, _)| b[i..].starts_with(sp.as_bytes())) {
                out.push(Tok::Op(*op));
                i += spelling.len();
            } else if c == b'"' {
                let end = b[i + 1..].iter().position(|&c| c == b'"').ok_or_else(|| Error::new("引号没收尾"))?;
                out.push(Tok::Word(String::from(&text[i + 1..i + 1 + end])));
                i += end + 2;
            } else if c == b'/' && b[i..].starts_with(b"/DISCARD/") {
                out.push(Tok::Word(String::from("/DISCARD/")));
                i += 9;
            } else if c == b'.' && b.get(i + 1).is_none_or(|n| !word(*n) || *n == b'=') {
                out.push(Tok::Word(String::from(".")));
                i += 1;
            } else if c.is_ascii_alphabetic() || matches!(c, b'_' | b'.' | b'$' | b'*' | b'?' | b'[') {
                let start = i;
                // ⚠ 词里可以有 `-` `+` `:` `=`（文件名、节名），但 `名字 =`、`a + b` 中间有空白所以拆得开；
                //    紧挨着的 `:` / `=` / `+` 不能吃进来（`.text:`、`a=b`）
                while i < b.len() && word(b[i]) && !matches!(b[i], b':' | b'=' | b'+' | b'!' | b'~' | b'^') {
                    i += 1;
                }
                out.push(Tok::Word(String::from(&text[start..i])));
            } else {
                out.push(Tok::Punct(char::from(c)));
                i += 1;
            }
        }
        Ok(out)
    }

    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.at)
    }

    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.at).cloned();
        self.at += 1;
        t
    }

    fn eat(&mut self, c: char) -> bool {
        let hit = self.peek() == Some(&Tok::Punct(c));
        self.at += usize::from(hit);
        hit
    }

    fn eat_word(&mut self, w: &str) -> bool {
        let hit = matches!(self.peek(), Some(Tok::Word(x)) if x == w);
        self.at += usize::from(hit);
        hit
    }

    fn expect(&mut self, c: char) -> Result<(), Error> {
        if self.eat(c) { Ok(()) } else { Err(Error::new(format!("要 `{c}`，见 {:?}", self.peek()))) }
    }

    fn word(&mut self) -> Result<String, Error> {
        match self.next() {
            Some(Tok::Word(w)) => Ok(w),
            t => Err(Error::new(format!("要名字，见 {t:?}"))),
        }
    }

    fn skip_parens(&mut self) -> Result<(), Error> {
        self.expect('(')?;
        let mut depth = 1;
        while depth > 0 {
            match self.next() {
                Some(Tok::Punct('(')) => depth += 1,
                Some(Tok::Punct(')')) => depth -= 1,
                None => return Err(Error::new("括号没收尾")),
                _ => {}
            }
        }
        Ok(())
    }

    /// 赋值（不是就回 None、不消耗）。
    fn assign(&mut self) -> Result<Option<Assign>, Error> {
        let start = self.at;
        let provide = matches!(self.peek(), Some(Tok::Word(w)) if w == "PROVIDE" || w == "PROVIDE_HIDDEN" || w == "HIDDEN");
        if provide {
            self.next();
            self.expect('(')?;
        }
        let name = match self.peek() {
            Some(Tok::Word(w)) => w.clone(),
            _ => {
                self.at = start;
                return Ok(None);
            }
        };
        self.next();
        let op = match self.next() {
            Some(Tok::Punct('=')) => Op::Set,
            Some(Tok::Op(op)) if op.is_assign() => op,
            _ => {
                self.at = start;
                return Ok(None);
            }
        };
        let value = self.expr()?;
        if provide {
            self.expect(')')?;
        }
        self.eat(';');
        Ok(Some(Assign { name, op, value, provide: provide && !matches!(&self.toks[start], Tok::Word(w) if w == "HIDDEN") }))
    }

    fn out_section(&mut self) -> Result<OutSec, Error> {
        let name = self.word()?;
        let mut sec = OutSec { name, addr: None, lma: None, align: None, noload: false, items: Vec::new(), fill: None, region: None, lma_region: None, phdrs: Vec::new() };
        // [地址] [(NOLOAD)] :
        while !self.eat(':') {
            if self.peek() == Some(&Tok::Punct('(')) && matches!(self.toks.get(self.at + 1), Some(Tok::Word(w)) if w == "NOLOAD" || w == "COPY" || w == "INFO" || w == "OVERLAY") {
                self.next();
                sec.noload = self.word()? == "NOLOAD";
                self.expect(')')?;
            } else {
                sec.addr = Some(self.expr()?);
            }
        }
        // AT(…) ALIGN(…) SUBALIGN(…)
        loop {
            if self.eat_word("AT") {
                self.expect('(')?;
                sec.lma = Some(self.expr()?);
                self.expect(')')?;
            } else if self.eat_word("ALIGN") {
                self.expect('(')?;
                sec.align = Some(self.expr()?);
                self.expect(')')?;
            } else if self.eat_word("SUBALIGN") {
                self.skip_parens()?;
            } else {
                break;
            }
        }
        self.expect('{')?;
        while !self.eat('}') {
            if self.eat(';') {
                continue;
            }
            if let Some(a) = self.assign()? {
                sec.items.push(Item::Assign(a));
                continue;
            }
            let size = match self.peek() {
                Some(Tok::Word(w)) => match w.as_str() {
                    "BYTE" => Some(1),
                    "SHORT" => Some(2),
                    "LONG" => Some(4),
                    "QUAD" => Some(8),
                    _ => None,
                },
                _ => None,
            };
            if let Some(n) = size {
                self.next();
                self.expect('(')?;
                let e = self.expr()?;
                self.expect(')')?;
                sec.items.push(Item::Data(n, e));
                continue;
            }
            let keep = self.eat_word("KEEP");
            if keep {
                self.expect('(')?;
            }
            let file = self.word()?;
            let mut sections = Vec::new();
            if self.eat('(') {
                while !self.eat(')') {
                    // EXCLUDE_FILE / SORT 一类：认了，只取里面的模式
                    let w = self.word()?;
                    if matches!(w.as_str(), "SORT" | "SORT_BY_NAME" | "SORT_BY_ALIGNMENT" | "SORT_NONE") {
                        self.expect('(')?;
                        while !self.eat(')') {
                            sections.push(self.word()?);
                        }
                    } else {
                        sections.push(w);
                    }
                }
            } else if file == "COMMON" {
                sections.push(String::from("COMMON"));
            }
            if keep {
                self.expect(')')?;
            }
            // `*(…)` 的文件模式是 `*`；`COMMON` 单写
            let (file, sections) = if sections.is_empty() { (String::from("*"), vec![file]) } else { (file, sections) };
            sec.items.push(Item::Input(Input { file, sections }));
        }
        // `> 区域` `AT> 区域` `:段` … `= 填充`（同 lld 的次序）
        if self.eat('>') {
            sec.region = Some(self.word()?);
        }
        if matches!(self.peek(), Some(Tok::Word(w)) if w == "AT") && self.toks.get(self.at + 1) == Some(&Tok::Punct('>')) {
            self.at += 2;
            if sec.lma.is_some() {
                return Err(Error::new(format!("输出节 {}：AT(…) 与 AT> 不能同时给", sec.name)));
            }
            sec.lma_region = Some(self.word()?);
        }
        while self.eat(':') {
            sec.phdrs.push(self.word()?);
        }
        if self.eat('=') {
            sec.fill = Some(self.expr()?);
        }
        self.eat(',');
        Ok(sec)
    }

    /// `名字 [(属性)] : ORIGIN = e, LENGTH = e`
    fn region(&mut self) -> Result<Region, Error> {
        let name = self.word()?;
        let (mut flags, mut inv_flags, mut neg_flags, mut neg_inv_flags) = (0u64, 0u64, 0u64, 0u64);
        if self.eat('(') {
            // 属性同 lld 的 readMemoryAttributes：`!` 之后的记进 neg_*
            let mut invert = false;
            while !self.eat(')') {
                let text = match self.next() {
                    Some(Tok::Word(w)) => w,
                    Some(Tok::Punct(c)) => c.to_string(),
                    t => return Err(Error::new(format!("MEMORY 区域 {name} 的属性：见 {t:?}"))),
                };
                for c in text.to_ascii_lowercase().chars() {
                    match c {
                        '!' => {
                            invert = !invert;
                            core::mem::swap(&mut flags, &mut neg_flags);
                            core::mem::swap(&mut inv_flags, &mut neg_inv_flags);
                        }
                        'w' => flags |= SHF_WRITE,
                        'x' => flags |= SHF_EXECINSTR,
                        'a' => flags |= SHF_ALLOC,
                        'r' => inv_flags |= SHF_WRITE,
                        _ => return Err(Error::new(format!("MEMORY 区域 {name}：不认识的属性 `{c}`"))),
                    }
                }
            }
            if invert {
                core::mem::swap(&mut flags, &mut neg_flags);
                core::mem::swap(&mut inv_flags, &mut neg_inv_flags);
            }
        }
        self.expect(':')?;
        let origin = self.memory_assign(["ORIGIN", "org", "o"])?;
        self.expect(',')?;
        let length = self.memory_assign(["LENGTH", "len", "l"])?;
        self.eat(';');
        Ok(Region { name, origin, length, flags, inv_flags, neg_flags, neg_inv_flags })
    }

    /// `ORIGIN = e`（或它的缩写）
    fn memory_assign(&mut self, names: [&str; 3]) -> Result<LExpr, Error> {
        let w = self.word()?;
        if !names.contains(&w.as_str()) {
            return Err(Error::new(format!("MEMORY：要 {}，见 `{w}`", names[0])));
        }
        self.expect('=')?;
        self.expr()
    }

    /// `名字 类型 [FILEHDR] [PHDRS] [AT(e)] [FLAGS(e)] ;`
    fn phdr(&mut self) -> Result<Phdr, Error> {
        let name = self.word()?;
        let kind = match self.next() {
            Some(Tok::Num(v)) => u32::try_from(v).map_err(|_| Error::new(format!("PHDRS {name}：段类型 {v:#x} 太大")))?,
            Some(Tok::Word(w)) => match w.as_str() {
                "PT_NULL" => 0,
                "PT_LOAD" => 1,
                "PT_DYNAMIC" => 2,
                "PT_INTERP" => 3,
                "PT_NOTE" => 4,
                "PT_SHLIB" => 5,
                "PT_PHDR" => 6,
                "PT_TLS" => 7,
                "PT_GNU_EH_FRAME" => 0x6474_e550,
                "PT_GNU_STACK" => 0x6474_e551,
                "PT_GNU_RELRO" => 0x6474_e552,
                _ => return Err(Error::new(format!("PHDRS {name}：不认识的段类型 `{w}`"))),
            },
            t => return Err(Error::new(format!("PHDRS {name}：要段类型，见 {t:?}"))),
        };
        let mut ph = Phdr { name, kind, filehdr: false, headers: false, at: None, flags: None };
        while !self.eat(';') {
            match self.next() {
                Some(Tok::Word(w)) if w == "FILEHDR" => ph.filehdr = true,
                Some(Tok::Word(w)) if w == "PHDRS" => ph.headers = true,
                Some(Tok::Word(w)) if w == "AT" => {
                    self.expect('(')?;
                    ph.at = Some(self.expr()?);
                    self.expect(')')?;
                }
                Some(Tok::Word(w)) if w == "FLAGS" => {
                    self.expect('(')?;
                    ph.flags = Some(self.expr()?);
                    self.expect(')')?;
                }
                t => return Err(Error::new(format!("PHDRS {}：不认识的属性 {t:?}", ph.name))),
            }
        }
        Ok(ph)
    }

    fn expr(&mut self) -> Result<LExpr, Error> {
        let c = self.binary(1)?;
        if self.eat('?') {
            let a = self.expr()?;
            self.expect(':')?;
            let b = self.expr()?;
            return Ok(LExpr::Cond(Box::new(c), Box::new(a), Box::new(b)));
        }
        Ok(c)
    }

    fn binop(&self) -> Option<(Op, u8)> {
        Some(match self.peek()? {
            Tok::Punct('*') => (Op::Mul, 6),
            Tok::Punct('/') => (Op::Div, 6),
            Tok::Punct('%') => (Op::Rem, 6),
            Tok::Punct('+') => (Op::Add, 5),
            Tok::Punct('-') => (Op::Sub, 5),
            Tok::Op(op @ (Op::Shl | Op::Shr)) => (*op, 4),
            Tok::Punct('<') => (Op::Lt, 3),
            Tok::Punct('>') => (Op::Gt, 3),
            Tok::Op(op @ (Op::Le | Op::Ge | Op::Eq | Op::Ne)) => (*op, 3),
            Tok::Punct('&') => (Op::And, 2),
            Tok::Punct('|') => (Op::Or, 2),
            Tok::Op(op @ (Op::LAnd | Op::LOr)) => (*op, 1),
            _ => return None,
        })
    }

    fn binary(&mut self, min: u8) -> Result<LExpr, Error> {
        let mut lhs = self.unary()?;
        while let Some((op, p)) = self.binop() {
            if p < min {
                break;
            }
            self.next();
            let rhs = self.binary(p + 1)?;
            lhs = LExpr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn unary(&mut self) -> Result<LExpr, Error> {
        match self.next() {
            Some(Tok::Num(v)) => Ok(LExpr::Num(v)),
            Some(Tok::Punct('-')) => Ok(LExpr::Neg(Box::new(self.unary()?))),
            Some(Tok::Punct('~')) => Ok(LExpr::Not(Box::new(self.unary()?))),
            Some(Tok::Punct('(')) => {
                let e = self.expr()?;
                self.expect(')')?;
                Ok(e)
            }
            Some(Tok::Word(w)) if w == "." => Ok(LExpr::Dot),
            Some(Tok::Word(w)) => {
                let f = match w.as_str() {
                    "ADDR" => Some(Of::Addr),
                    "SIZEOF" => Some(Of::Sizeof),
                    "LOADADDR" => Some(Of::Loadaddr),
                    "ALIGNOF" => Some(Of::Alignof),
                    "ORIGIN" => Some(Of::Origin),
                    "LENGTH" => Some(Of::Length),
                    _ => None,
                };
                if let Some(f) = f {
                    self.expect('(')?;
                    let s = self.word()?;
                    self.expect(')')?;
                    return Ok(LExpr::Of(f, s));
                }
                match w.as_str() {
                    "ALIGN" => {
                        self.expect('(')?;
                        let a = self.expr()?;
                        let b = if self.eat(',') { Some(Box::new(self.expr()?)) } else { None };
                        self.expect(')')?;
                        Ok(match b {
                            Some(b) => LExpr::Align(b, Some(Box::new(a))),
                            None => LExpr::Align(Box::new(a), None),
                        })
                    }
                    "DEFINED" => {
                        self.expect('(')?;
                        let s = self.word()?;
                        self.expect(')')?;
                        Ok(LExpr::Defined(s))
                    }
                    "MAX" | "MIN" => {
                        self.expect('(')?;
                        let a = self.expr()?;
                        self.expect(',')?;
                        let b = self.expr()?;
                        self.expect(')')?;
                        Ok(if w == "MAX" { LExpr::Max(Box::new(a), Box::new(b)) } else { LExpr::Min(Box::new(a), Box::new(b)) })
                    }
                    "ABSOLUTE" => {
                        self.expect('(')?;
                        let a = self.expr()?;
                        self.expect(')')?;
                        Ok(a)
                    }
                    "CONSTANT" => {
                        self.expect('(')?;
                        let c = self.word()?;
                        self.expect(')')?;
                        match c.as_str() {
                            "MAXPAGESIZE" => Ok(LExpr::PageSize),
                            "COMMONPAGESIZE" => Ok(LExpr::Num(0x1000)),
                            _ => Err(Error::new(format!("CONSTANT({c})"))),
                        }
                    }
                    "SIZEOF_HEADERS" => Ok(LExpr::SizeofHeaders),
                    _ => Ok(LExpr::Sym(w)),
                }
            }
            t => Err(Error::new(format!("要表达式，见 {t:?}"))),
        }
    }
}

/// 通配（`*` `?` `[…]`）。
#[must_use]
pub(super) fn glob(pattern: &str, text: &str) -> bool {
    let (p, t) = (pattern.as_bytes(), text.as_bytes());
    let (mut pi, mut ti) = (0, 0);
    let (mut star, mut mark) = (None, 0);
    while ti < t.len() {
        if pi < p.len() && p[pi] == b'[' {
            if let Some(end) = p[pi..].iter().position(|&c| c == b']') {
                let set = &p[pi + 1..pi + end];
                let (neg, set) = match set.first() {
                    Some(b'!' | b'^') => (true, &set[1..]),
                    _ => (false, set),
                };
                let mut hit = false;
                let mut k = 0;
                while k < set.len() {
                    if k + 2 < set.len() && set[k + 1] == b'-' {
                        hit |= (set[k]..=set[k + 2]).contains(&t[ti]);
                        k += 3;
                    } else {
                        hit |= set[k] == t[ti];
                        k += 1;
                    }
                }
                if hit != neg {
                    pi += end + 1;
                    ti += 1;
                    continue;
                }
            }
        } else if pi < p.len() && (p[pi] == b'?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
            continue;
        } else if pi < p.len() && p[pi] == b'*' {
            star = Some(pi);
            mark = ti;
            pi += 1;
            continue;
        }
        match star {
            Some(s) => {
                pi = s + 1;
                mark += 1;
                ti = mark;
            }
            None => return false,
        }
    }
    p[pi..].iter().all(|&c| c == b'*')
}
