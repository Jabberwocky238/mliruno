//! 不定长编码的 `mcfmt` / `asmfmt`（x86）：Intel SDM 的 Opcode 列与 Instruction 列，操作数的位置上写字段名，
//! 生成标准的 `AsmParse` / `AsmPrint` / `MCParse` / `MCPrint`。
//!
//! ```text
//! asmfmt = "vaddpd $dst:ymm1, $src1:ymm2, $addr:m256"
//! mcfmt  = "VEX.256.66.0F.WIG(src1) 58 /r(dst, addr)"
//! ```
//!
//! - 两串都用 `|` 分行，行数相同；`wN:` 开头的行只用于 `width` 为 N 的 op。
//! - `mcfmt`：`/r(reg, rm)`、`/0(rm)`、`VEX..(vvvv)`、`+rd(f)`、`/is4(f)`、`ib(f)`；`acc(f)` 是隐含的累加器；`disp8*N` 定死 EVEX
//!   位移的倍数。`{dst, src1}`：又读又写的操作数，结果与读入的旧值是同一寄存器；两个都是结果时是一对掩码寄存器。
//! - `asmfmt`：`$f:类`；`<cl>`、`srcidx8` 这类写死的操作数没有字段。
//! - 字段 `addr`（连同 `base`、`index`）是内存；`mask`、`merge`、`zero`、`bcst`、`rc`、`msize`、`enc`、`seg`、`asize`、`dfv`、`width`
//!   按名字取用。
//! - 两串里都没出现的寄存器字段是隐式读写的：字段名就是寄存器名（写的加 `_out`；条件标志读 `flags`、写 `eflags`；
//!   改写后的写掩码 `mask_out`）。名字对不上时在行里写明 `rax=ax`，写了就以写的为准。
//!
//! 编码表在编译期解析成常量（`x86_table.rs`），编解码在 x86 方言的 `sdm` 模块，这里只认出字段在哪个位置、把字段收拢成 `vinsn::Vals` 再拆回来。

use std::collections::BTreeMap;

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Error, LitStr};

use super::{Arity, Field, Role, Schema, arity_of};
use crate::x86_table::Table;

/// `mcfmt` 是不是这种写法：有 `/r`、`/digit`，或有不全是 0 / 1 的两位十六进制（定长写法只有二进制位与 `f:n`）
pub fn is_varlen(mc: &str) -> bool {
    let hex = |t: &str| t.len() == 2 && t.bytes().all(|c| c.is_ascii_digit() || (b'A'..=b'F').contains(&c)) && !t.bytes().all(|c| c == b'0' || c == b'1');
    // `B8+rd(dst)`：只看字节本身
    mc.contains('/') || tokens(mc).iter().any(|t| hex(t.split('+').next().unwrap_or("")))
}

/// 按空白切开，括号里的不切
fn tokens(s: &str) -> Vec<String> {
    let (mut out, mut cur, mut depth) = (Vec::new(), String::new(), 0usize);
    for c in s.chars() {
        match c {
            '(' | '{' => depth += 1,
            ')' | '}' => depth = depth.saturating_sub(1),
            c if c.is_whitespace() && depth == 0 => {
                if !cur.is_empty() {
                    out.push(core::mem::take(&mut cur));
                }
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// 一个位置上的字段：一个，或 `{a, b}` 一对
type Place = Vec<String>;

/// `dst, addr` / `{dst, src1}, addr`
fn places(s: &str) -> Vec<Place> {
    let (mut out, mut cur, mut group) = (Vec::new(), Place::new(), false);
    for part in s.split(',') {
        let t = part.trim();
        group |= t.starts_with('{');
        let end = t.ends_with('}');
        cur.push(t.trim_matches(|c| c == '{' || c == '}').trim().to_string());
        if !group || end {
            out.push(core::mem::take(&mut cur));
            group = false;
        }
    }
    out
}

/// 操作数的角色（`vinsn::Role`）
#[derive(Clone, PartialEq)]
enum Kind {
    Def,
    Use,
    Tied,
    KPair,
    Mem,
    Imm,
    Imm2,
    Fixed,
    St,
    Sys(u8),
    Str(u8),
}

/// 一行（或一种宽度）里字段的用法
#[derive(Clone, PartialEq)]
struct Spec {
    roles: Vec<Kind>,
    /// 读的寄存器字段，按交给编码器的次序（末尾依次是隐式读的、条件标志）
    uses: Vec<String>,
    /// 写的寄存器字段
    defs: Vec<String>,
    /// 隐式读写的寄存器名
    reads: Vec<String>,
    writes: Vec<String>,
}

struct Row {
    width: Option<u8>,
    /// 交给编码器的 Opcode 列（字段去掉，末尾补上各操作数的位置）
    mc: String,
    asm: String,
    spec: Spec,
}

/// 编码器按名字取用、不在格式串里出现的字段
const MODIFIERS: [&str; 14] = ["base", "index", "mask", "merge", "zero", "bcst", "rc", "msize", "enc", "seg", "asize", "dfv", "width", "addr"];

struct Gen<'s> {
    s: &'s Schema,
    err: &'s dyn Fn(String) -> Error,
}

impl Gen<'_> {
    fn fail<T>(&self, m: String) -> syn::Result<T> {
        Err((self.err)(m))
    }

    fn field(&self, n: &str) -> syn::Result<&Field> {
        self.s.fields.iter().find(|f| f.ident == n && !matches!(f.role, Role::TypeVar)).ok_or_else(|| (self.err)(format!("`{n}` 不是字段")))
    }

    fn has(&self, n: &str) -> bool {
        self.field(n).is_ok()
    }

    fn is_result(&self, n: &str) -> syn::Result<bool> {
        Ok(matches!(self.field(n)?.role, Role::Result { .. }))
    }

    /// 位置 `p` 上的字段的角色；`class` 是汇编里写的类
    fn kind(&self, p: &Place, letter: char, class: &str) -> syn::Result<Kind> {
        Ok(match &p[..] {
            [f] if f == "addr" => Kind::Mem,
            [f] => match self.field(f)?.role {
                Role::Result { .. } => Kind::Def,
                Role::Operand { .. } => Kind::Use,
                Role::Prop { .. } => match (letter, class.trim_end_matches(|c: char| c.is_ascii_digit())) {
                    ('I', _) => Kind::Imm,
                    ('J', _) => Kind::Imm2,
                    (_, "st") => Kind::St,
                    (_, "sreg") => Kind::Sys(0),
                    (_, "cr") => Kind::Sys(1),
                    (_, "dr") => Kind::Sys(2),
                    _ => return self.fail(format!("属性 `{f}` 不能放在寄存器的位置")),
                },
                _ => return self.fail(format!("`{f}` 不能作操作数")),
            },
            [a, b] => match (self.is_result(a)?, self.is_result(b)?) {
                (true, true) => Kind::KPair,
                (true, false) => Kind::Tied,
                _ => return self.fail(format!("`{{{a}, {b}}}`：先写结果字段")),
            },
            _ => return self.fail("一个位置至多两个字段".into()),
        })
    }

    fn row(&self, mc: &str, asm: &str) -> syn::Result<Row> {
        let mc = mc.trim();
        let (width, body) = match mc.strip_prefix('w').and_then(|r| r.split_once(':')).and_then(|(n, r)| Some((n.parse::<u8>().ok()?, r))) {
            Some((n, r)) => (Some(n), r),
            None => (None, mc),
        };
        // 位置（Op/En 的字母；`X` 是累加器）→ 字段
        let mut at: BTreeMap<char, Place> = BTreeMap::new();
        let (mut out, mut implicit, mut imms) = (Vec::new(), Vec::new(), 0);
        for t in tokens(body) {
            if let Some((f, r)) = t.split_once('=') {
                implicit.push((f.to_string(), r.to_string()));
                continue;
            }
            let (head, args) = match t.split_once('(') {
                Some((h, a)) => (h, places(a.strip_suffix(')').ok_or_else(|| (self.err)(format!("`{t}` 的括号没有闭合")))?)),
                None => (&*t, Vec::new()),
            };
            let letters: Vec<char> = match head {
                "/r" => vec!['R', 'M'],
                "/is4" if args.len() == 2 => vec!['L', 'I'],
                "/is4" => vec!['L'],
                "acc" => vec!['X'],
                h if h.starts_with('/') => vec!['M'],
                h if h.contains('+') => vec!['O'],
                h if h.starts_with("VEX.") || h.starts_with("EVEX.") || h.starts_with("XOP.") => vec!['V'],
                "ib" | "iw" | "id" | "io" if !args.is_empty() => {
                    imms += 1;
                    let mem = args[0].first().is_some_and(|f| f == "addr");
                    vec![if mem { 'A' } else if imms == 1 { 'I' } else { 'J' }]
                }
                h if args.is_empty() => {
                    out.push(h.to_string());
                    continue;
                }
                h => return self.fail(format!("`{h}` 上不能写字段")),
            };
            // `VEX..` 不用 vvvv 时不写字段
            if !(args.is_empty() && letters == ['V']) && args.len() != letters.len() {
                return self.fail(format!("`{head}` 应写 {} 个字段", letters.len()));
            }
            for (c, a) in letters.into_iter().zip(args) {
                if at.insert(c, a).is_some() {
                    return self.fail(format!("`{mc}`：同一位置写了两次"));
                }
            }
            if head != "acc" {
                out.push(head.to_string());
            }
        }
        let (asm, ops) = self.asm(asm)?;
        let (mut en, mut roles, mut uses, mut defs, mut used) = (String::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (f, class) in &ops {
            let Some(f) = f else {
                en.push(if class.starts_with('<') { 'F' } else { 'S' });
                roles.push(match class {
                    c if c.starts_with('<') => Kind::Fixed,
                    c if c.starts_with("srcidx") => Kind::Str(0),
                    c if c.starts_with("dstidx") => Kind::Str(1),
                    c => return self.fail(format!("操作数 `{c}` 要写字段：`$字段:{c}`")),
                });
                continue;
            };
            let Some((&letter, place)) = at.iter().find(|(_, p)| p[0] == *f) else { return self.fail(format!("`${f}` 不在 mcfmt 的行 `{mc}` 里")) };
            en.push(letter);
            used.push(letter);
            let k = self.kind(place, letter, class)?;
            match k {
                Kind::Def => defs.push(f.clone()),
                Kind::KPair => defs.extend(place.iter().cloned()),
                Kind::Use => uses.push(f.clone()),
                Kind::Tied => {
                    defs.push(f.clone());
                    uses.push(place[1].clone());
                }
                _ => {}
            }
            roles.push(k);
        }
        if let Some((_, p)) = at.iter().find(|(c, _)| !used.contains(c)) {
            return self.fail(format!("`{}` 不在 asmfmt 的行 `{asm}` 里", p[0]));
        }
        let en = match &*en {
            "" => "ZO",
            "XI" => "I",
            e if e.contains('X') => return self.fail(format!("行 `{mc}`：累加器只能与一个立即数一起")),
            e => e,
        };
        out.push(format!("({en})"));
        let (mut reads, mut writes) = (Vec::new(), Vec::new());
        for (f, r) in implicit {
            if self.is_result(&f)? {
                defs.push(f);
                writes.push(r);
            } else {
                uses.push(f);
                reads.push(r);
            }
        }
        let prefix = width.map_or_else(String::new, |w| format!("w{w}: "));
        Ok(Row { width, mc: format!("{prefix}{}", out.join(" ")), asm, spec: Spec { roles, uses, defs, reads, writes } })
    }

    /// 汇编的一行：去掉字段名的文字，与各操作数（字段、类）
    #[allow(clippy::type_complexity)]
    fn asm(&self, src: &str) -> syn::Result<(String, Vec<(Option<String>, String)>)> {
        let (mut text, mut ops, mut rest) = (String::new(), Vec::new(), src.trim());
        while let Some(i) = rest.find('$') {
            text.push_str(&rest[..i]);
            let Some((f, r)) = rest[i + 1..].split_once(':') else { return self.fail(format!("asmfmt 的字段写 `$字段:类`：`{src}`")) };
            text.push('\u{1}');
            text.push_str(f);
            text.push('\u{1}');
            rest = r;
        }
        text.push_str(rest);
        // 操作数之前：伪前缀（`{evex}`）、助记符（`rep` 等连同后一个词）、`{dfv}`
        let mut words = text.split_whitespace().peekable();
        while words.next_if(|w| w.starts_with('{') && !w.starts_with("{dfv")).is_some() {}
        if words.next().is_some_and(|w| matches!(w, "rep" | "repne" | "lock" | "notrack")) {
            words.next();
        }
        words.next_if(|w| *w == "{dfv}");
        let list = words.collect::<Vec<_>>().join(" ");
        for op in list.split(',').map(str::trim).filter(|o| !o.is_empty()) {
            let (f, class) = match op.strip_prefix('\u{1}').and_then(|r| r.split_once('\u{1}')) {
                Some((f, c)) => (Some(f.to_string()), c),
                None => (None, op),
            };
            ops.push((f, class.split([' ', '{']).next().unwrap_or("").to_string()));
        }
        let mut plain = String::new();
        for (i, part) in text.split('\u{1}').enumerate() {
            if i % 2 == 0 {
                plain.push_str(part);
            }
        }
        Ok((plain, ops))
    }

    /// 补上没写明的隐式寄存器、条件标志、改写后的写掩码
    fn finish(&self, spec: &mut Spec, listed: bool, bound: &[String]) -> syn::Result<()> {
        if !listed {
            for f in &self.s.fields {
                let n = f.ident.to_string();
                if f.arity == Arity::Variadic || bound.contains(&n) || MODIFIERS.contains(&&*n) || matches!(&*n, "flags" | "eflags" | "mask_out") {
                    continue;
                }
                match f.role {
                    Role::Operand { .. } => {
                        spec.uses.push(n.clone());
                        spec.reads.push(n);
                    }
                    Role::Result { .. } => {
                        spec.writes.push(n.strip_suffix("_out").unwrap_or(&n).to_string());
                        spec.defs.push(n);
                    }
                    Role::Prop { .. } => return self.fail(format!("属性 `{n}` 没有用到")),
                    _ => {}
                }
            }
        }
        if self.has("flags") {
            spec.uses.push("flags".into());
        }
        for n in ["eflags", "mask_out"] {
            if self.has(n) {
                spec.defs.push(n.into());
            }
        }
        Ok(())
    }

    /// 寄存器名的种类与编号
    fn reg(&self, n: &str) -> syn::Result<TokenStream> {
        const R16: [&str; 8] = ["ax", "cx", "dx", "bx", "sp", "bp", "si", "di"];
        let num = |p: &str| n.strip_prefix(p).and_then(|x| x.parse::<u8>().ok());
        let gpr = |bits: u8, i: usize| {
            let i = i as u8;
            quote!((sdm::Opnd::R(#bits), #i))
        };
        if let Some(i) = ["al", "cl", "dl", "bl"].iter().position(|x| *x == n) {
            return Ok(gpr(8, i));
        }
        if let Some(i) = R16.iter().position(|x| *x == n) {
            return Ok(gpr(16, i));
        }
        for (p, bits) in [("e", 32), ("r", 64)] {
            if let Some(i) = n.strip_prefix(p).and_then(|r| R16.iter().position(|x| *x == r)) {
                return Ok(gpr(bits, i));
            }
        }
        if n == "x87" {
            return Ok(quote!((sdm::Opnd::X87, 0)));
        }
        if let Some(i) = num("xmm") {
            return Ok(quote!((sdm::Opnd::V(0), #i)));
        }
        if let Some(i) = num("ymm") {
            return Ok(quote!((sdm::Opnd::V(1), #i)));
        }
        if let Some(i) = num("tmm") {
            return Ok(quote!((sdm::Opnd::T, #i)));
        }
        if let Some(i) = num("mm") {
            return Ok(quote!((sdm::Opnd::MM, #i)));
        }
        if let Some(i) = num("r").filter(|i| (8..16).contains(i)) {
            return Ok(gpr(64, usize::from(i)));
        }
        self.fail(format!("`{n}` 不是寄存器名：隐式读写的字段名应是寄存器名，或在行里写 `{n}=寄存器`"))
    }

    /// `(角色, 隐式读写)`
    fn spec_tokens(&self, spec: &Spec) -> syn::Result<(TokenStream, TokenStream)> {
        let roles = spec.roles.iter().map(|k| match k {
            Kind::Def => quote!(vinsn::Role::Def),
            Kind::Use => quote!(vinsn::Role::Use),
            Kind::Tied => quote!(vinsn::Role::Tied),
            Kind::KPair => quote!(vinsn::Role::KPair),
            Kind::Mem => quote!(vinsn::Role::Mem),
            Kind::Imm => quote!(vinsn::Role::Imm),
            Kind::Imm2 => quote!(vinsn::Role::Imm2),
            Kind::Fixed => quote!(vinsn::Role::Fixed),
            Kind::St => quote!(vinsn::Role::St),
            Kind::Sys(k) => quote!(vinsn::Role::Sys(#k)),
            Kind::Str(k) => quote!(vinsn::Role::Str(#k)),
        });
        let regs = |v: &[String]| v.iter().map(|r| self.reg(r)).collect::<syn::Result<Vec<_>>>();
        let (uses, defs) = (regs(&spec.reads)?, regs(&spec.writes)?);
        let (read, write, kwb) = (self.has("flags"), self.has("eflags"), self.has("mask_out"));
        Ok((quote!(&[#(#roles),*]), quote!(vinsn::Flags { read: #read, write: #write, uses: &[#(#uses),*], defs: &[#(#defs),*], kwb: #kwb })))
    }

    /// 收拢：结果类型、读的值
    fn gather(&self, spec: &Spec) -> syn::Result<(TokenStream, TokenStream)> {
        let root = &self.s.root;
        let mut defs = Vec::new();
        for n in &spec.defs {
            let f = self.field(n)?;
            let id = &f.ident;
            defs.push(match (f.reg, f.arity) {
                (true, Arity::One) => quote!(#root::Reg::ty(self.#id, ssa.cfg().interners())),
                // 只在部分宽度才有的结果
                (false, Arity::Optional) => quote!(self.#id.unwrap_or_else(|| #root::Reg::ty(reg::Gpr::default(), ssa.cfg().interners()))),
                _ => return self.fail(format!("结果 `{n}` 须是寄存器类型或 `Option<Ty>`")),
            });
        }
        let mut uses = Vec::new();
        for n in &spec.uses {
            let f = self.field(n)?;
            let id = &f.ident;
            uses.push(if f.arity == Arity::Optional { quote!(self.#id.unwrap_or_default()) } else { quote!(self.#id) });
        }
        Ok((quote!(::std::vec![#(#defs),*]), quote!(::std::vec![#(#uses),*])))
    }

    /// 拆回字段
    fn scatter(&self, spec: &Spec) -> syn::Result<TokenStream> {
        let root = &self.s.root;
        let mut out = TokenStream::new();
        for n in &spec.uses {
            let f = self.field(n)?;
            let id = &f.ident;
            out.extend(if f.arity == Arity::Optional { quote!(op.#id = u.next();) } else { quote!(op.#id = u.next().unwrap_or_default();) });
        }
        for n in &spec.defs {
            let f = self.field(n)?;
            let id = &f.ident;
            out.extend(if f.reg {
                quote!(op.#id = t.next().and_then(|x| #root::Reg::from_type(ssa.cfg().interners(), x).ok()).unwrap_or_default();)
            } else {
                quote!(op.#id = t.next();)
            });
        }
        Ok(out)
    }

    /// 按名字取用的属性、内存与掩码：`Vals` 的各项，与读回
    fn plain(&self) -> (TokenStream, TokenStream) {
        let (mut put, mut take) = (TokenStream::new(), TokenStream::new());
        if self.has("addr") {
            put.extend(quote!(mem: mem::Mem::of(self.base, self.index, &self.addr),));
            take.extend(quote!(op.base = v.mem.base; op.index = v.mem.index; op.addr = v.mem.addr();));
        }
        for n in ["imm", "imm2", "st", "sreg", "seg", "asize", "mask", "merge", "zero", "bcst", "rc", "msize", "enc"] {
            if self.has(n) {
                let id = format_ident!("{n}");
                put.extend(quote!(#id: self.#id,));
                take.extend(quote!(op.#id = v.#id;));
            }
        }
        if self.has("dfv") {
            put.extend(quote!(dfv: ::core::option::Option::Some(self.dfv),));
            take.extend(quote!(op.dfv = v.dfv.unwrap_or(0);));
        }
        (put, take)
    }
}

pub fn expand(s: &Schema, mc: &LitStr, asm: Option<&LitStr>) -> syn::Result<TokenStream> {
    let Some(asm) = asm else { return Err(Error::new(mc.span(), format!("{}: 不定长编码的 mcfmt 要与 asmfmt 一起写", s.op))) };
    let err = |m: String| Error::new(mc.span(), format!("{}: {m}", s.op));
    let g = Gen { s, err: &err };
    let (root, ident, op) = (&s.root, &s.ident, &s.op);
    let (mc, asm) = (mc.value(), asm.value());
    let (mc, asm): (Vec<&str>, Vec<&str>) = (mc.split('|').collect(), asm.split('|').collect());
    if mc.len() != asm.len() {
        return g.fail(format!("mcfmt 有 {} 行，asmfmt 有 {} 行", mc.len(), asm.len()));
    }
    let mut rows = mc.iter().zip(&asm).map(|(m, a)| g.row(m, a)).collect::<syn::Result<Vec<Row>>>()?;
    // 任一行写明了隐式寄存器就全照写的；否则按字段名
    let listed = rows.iter().any(|r| !r.spec.reads.is_empty() || !r.spec.writes.is_empty());
    let mut bound: Vec<String> = rows.iter().flat_map(|r| r.spec.uses.iter().chain(&r.spec.defs).cloned()).collect();
    bound.extend(["imm", "imm2", "st", "sreg"].map(String::from));
    for r in &mut rows {
        g.finish(&mut r.spec, listed, &bound)?;
    }
    let widths: Vec<Option<u8>> = rows.iter().map(|r| r.width).collect();
    if widths.iter().any(Option::is_some) != (g.has("width") && widths.iter().all(Option::is_some)) {
        return g.fail("各行都写 `wN:`，且有字段 `width`；或者都不写".into());
    }
    // 每种宽度一份（没有宽度的只有一份）：同一份里各行的字段用法须相同
    let mut specs: Vec<(Option<u8>, Spec)> = Vec::new();
    for r in &rows {
        match specs.iter().find(|(w, _)| *w == r.width) {
            Some((_, x)) if *x != r.spec => return g.fail(format!("行 `{}` 的字段用法与前面的行不同", r.mc)),
            Some(_) => {}
            None => specs.push((r.width, r.spec.clone())),
        }
    }
    let (put, take) = g.plain();
    let (src_mc, src_asm) = (rows.iter().map(|r| &*r.mc).collect::<Vec<_>>().join(" | "), rows.iter().map(|r| &*r.asm).collect::<Vec<_>>().join(" | "));
    let table = Table::parse(op, &src_mc, Some(&src_asm)).map_err(err)?;
    let (table_rows, patterns, mnemonics) = (table.rows(), table.patterns(), table.mnemonics());
    let width_of = |w: u8| format_ident!("W{w}");
    let row_width: Vec<_> = widths.iter().flatten().map(|w| width_of(*w)).collect();
    let optional = g.has("width") && arity_of(&g.field("width")?.ty).0 == Arity::Optional;
    let same = specs.windows(2).all(|w| w[0].1 == w[1].1);
    let (args, bind) = if row_width.is_empty() || (optional && same) {
        let spec = &specs[0].1;
        let ((roles, flags), (defs, uses), scatter) = (g.spec_tokens(spec)?, g.gather(spec)?, g.scatter(spec)?);
        // 没有寄存器结果定宽度的（比较、写内存）：宽度必须给，不按读的值的类型猜
        let no_width = format!("{op}：没给操作宽度 width");
        let (need, group, width) = if optional {
            (
                quote!(let ::core::option::Option::Some(width) = self.width else { return ::core::result::Result::Err(#root::PrintError::new(#no_width)) };),
                quote!(width: ::core::option::Option::Some(width), group: width.bits(),),
                quote!(op.width = [#(vinsn::OpWidth::#row_width),*].get(row).copied();),
            )
        } else {
            (quote!(), quote!(), quote!())
        };
        (
            quote! {
                #need
                let v = vinsn::Vals { defs: #defs, uses: #uses, #put #group ..::core::default::Default::default() };
                vinsn::args(ROLES, FLAGS, &v, ssa, #op)
            },
            (
                quote! {
                    const ROLES: &[vinsn::Role] = #roles;
                    const FLAGS: vinsn::Flags = #flags;
                },
                quote! {
                    let v = vinsn::bind(TABLE.rows, ROLES, FLAGS, d, ssa, p, #op)?;
                    let (mut u, mut t) = (v.uses.iter().copied(), v.defs.iter().copied());
                    let mut op = Self::default();
                    #width
                    #take
                    #scatter
                },
            ),
        )
    } else {
        if optional {
            return g.fail("各宽度用法不同时 `width` 须是 `OpWidth`".into());
        }
        let (mut specs_arms, mut gather, mut scatter) = (Vec::new(), Vec::new(), Vec::new());
        for (w, spec) in &specs {
            let w = width_of(w.unwrap_or(0));
            let ((roles, flags), (defs, uses), back) = (g.spec_tokens(spec)?, g.gather(spec)?, g.scatter(spec)?);
            specs_arms.push(quote!(vinsn::OpWidth::#w => ::core::option::Option::Some((#roles, #flags))));
            gather.push(quote!(vinsn::OpWidth::#w => (#defs, #uses)));
            scatter.push(quote!(vinsn::OpWidth::#w => { #back }));
        }
        let missing = specs.len() < 4;
        let none = if missing { quote!(_ => ::core::option::Option::None,) } else { quote!() };
        let empty = if missing { quote!(_ => (::std::vec![], ::std::vec![]),) } else { quote!() };
        let skip = if missing { quote!(_ => {}) } else { quote!() };
        (
            quote! {
                let ::core::option::Option::Some((roles, flags)) = spec(self.width) else {
                    return ::core::result::Result::Err(#root::PrintError::new(::std::format!("{}：没有 {} 位的形式", #op, self.width.bits())));
                };
                let (defs, uses) = match self.width { #(#gather,)* #empty };
                let v = vinsn::Vals { defs, uses, #put group: self.width.bits(), ..::core::default::Default::default() };
                vinsn::args(roles, flags, &v, ssa, #op)
            },
            (
                quote! {
                    /// 各宽度的角色与隐式读写
                    fn spec(w: vinsn::OpWidth) -> ::core::option::Option<(&'static [vinsn::Role], vinsn::Flags)> {
                        match w { #(#specs_arms,)* #none }
                    }
                },
                quote! {
                    let width = [#(vinsn::OpWidth::#row_width),*].get(row).copied().unwrap_or_default();
                    let ::core::option::Option::Some((roles, flags)) = spec(width) else {
                        return ::core::result::Result::Err(#root::ParseError::new(0, ::std::format!("{}：没有 {} 位的形式", #op, width.bits())));
                    };
                    let v = vinsn::bind(TABLE.rows, roles, flags, d, ssa, p, #op)?;
                    let (mut u, mut t) = (v.uses.iter().copied(), v.defs.iter().copied());
                    let mut op = Self::default();
                    op.width = width;
                    #take
                    match width { #(#scatter)* #skip }
                },
            ),
        )
    };
    let (items, bind) = bind;
    Ok(quote! {
        const _: () = {
            #[allow(unused_imports)]
            use crate::dialects::x86::{mem, reg, sdm, vinsn};

            const TABLE: sdm::Table = sdm::Table { op: #op, rows: #table_rows, patterns: #patterns };

            #items

            impl #ident {
                /// 字段换成编码器的操作数
                fn __args(&self, ssa: &#root::StaticSingleAssignment<'_>) -> ::core::result::Result<sdm::Args, #root::PrintError> {
                    #args
                }

                /// 读到的操作数拆成字段：读寄存器、登记写入
                #[allow(unused_variables, unused_mut, clippy::field_reassign_with_default)]
                fn __bind<'a>(d: sdm::Decoded, ssa: &mut #root::StaticSingleAssignment<'_>, p: &mut impl sdm::Track) -> ::core::result::Result<Self, #root::ParseError> {
                    let row = d.row;
                    #bind
                    ::core::result::Result::Ok(op)
                }
            }

            impl<'a> #root::AsmParse<'a> for #ident {
                const MNEMONICS: &'static [&'static str] = #mnemonics;

                fn asm_parse(_: &#root::Context, ssa: &mut #root::StaticSingleAssignment<'_>, p: &mut #root::AsmCursor<'_>) -> ::core::result::Result<Self, #root::ParseError> {
                    let d = sdm::read_asm(&TABLE, p)?;
                    Self::__bind(d, ssa, p)
                }
            }

            impl #root::AsmPrint for #ident {
                fn asm_print(&self, _: &#root::Context, ssa: &#root::StaticSingleAssignment<'_>, p: &#root::AsmPrinter) -> ::core::result::Result<::std::string::String, #root::PrintError> {
                    sdm::write_asm(&TABLE, &self.__args(ssa)?, p)
                }
            }

            impl<'a> #root::MCParse<'a> for #ident {
                const MATCH: &'static [(u64, u64)] = TABLE.patterns;

                fn mc_parse(_: &#root::Context, ssa: &mut #root::StaticSingleAssignment<'_>, p: &mut #root::McCursor<'_>) -> ::core::result::Result<Self, #root::ParseError> {
                    let d = sdm::read_mc(&TABLE, p)?;
                    Self::__bind(d, ssa, p)
                }
            }

            impl #root::MCPrint for #ident {
                fn mc_print(&self, _: &#root::Context, ssa: &#root::StaticSingleAssignment<'_>, out: &mut #root::McOut) -> ::core::result::Result<(), #root::PrintError> {
                    sdm::write_mc(&TABLE, &self.__args(ssa)?, out)
                }
            }
        };
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_varlen_from_bit_patterns() {
        assert!(is_varlen("66 0F 58 /r({dst, src1}, addr)"));
        assert!(is_varlen("01 /r(src, addr)"));
        assert!(is_varlen("CC") && is_varlen("90") && is_varlen("REX.W B8+rd(dst) io(imm)"));
        assert!(!is_varlen("0000000 rs2:5 rs1:5 000 rd:5 0110011"));
        assert!(!is_varlen("11 rd.num:5 01 {rd.wide, rn.wide}:1"));
    }

    #[test]
    fn splits_places() {
        assert_eq!(tokens("w8: 0F /r({dst, src1}, addr) ib(imm)"), ["w8:", "0F", "/r({dst, src1}, addr)", "ib(imm)"]);
        assert_eq!(places("{dst, src1}, addr"), [vec!["dst".to_string(), "src1".into()], vec!["addr".into()]]);
        assert_eq!(places("imm"), [vec!["imm".to_string()]]);
    }
}
