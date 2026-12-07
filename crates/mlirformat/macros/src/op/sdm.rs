//! SDM 形式的 `mcfmt`（带 `op_en = ".."` 时；x86 这类不定长编码）：按 Intel SDM 的 Opcode 列与 Op/En 写，
//! 在编译期解析成编码表，生成 `MCParse` / `MCPrint`。
//!
//! `mcfmt` 是 `|` 分隔的若干行，每行：`[位宽:] Opcode 列 [(Op/En)]`，例如
//! `"8: 10 /r | 16: 66 11 /r | 32: 11 /r | 64: REX.W 11 /r | 8: 12 /r (RM)"`。
//!
//! - 位宽 `8` / `16` / `32` / `64`：这一行编码哪个位宽的操作（不写：不分位宽）。
//! - Opcode 列：前缀 `66` / `F2` / `F3`（后面还有 opcode 字节时）、`REX.W`、opcode 字节（两位十六进制，
//!   最后一个可带 `+rb` / `+rw` / `+rd` / `+ro` / `+cc`）、`/r` 或 `/0`..`/7`、`ib` / `iw` / `id` / `io` / `cb` / `cd`。
//! - Op/En（行末括号里的覆盖宏参数 `op_en`）：`MR` `RM` `MI` `M` `I`（ALU 表的 AL/AX/EAX/RAX + 立即数）
//!   `O` `OI` `D` `ZO`；各字母依次是汇编里的第 1、2 个操作数的位置。
//!
//! 生成的代码调 op 所在方言模块的 `super::sdm`（方言共用编码器）：编码表是 op 的关联常量 `SDM: &[super::sdm::Row]`，
//! `MCPrint` 为 `super::sdm::encode(Self::SDM, &SdmOp::sdm_args(self, ssa)?, ..)`，`MCParse` 为
//! `SdmOp::from_sdm(super::sdm::decode(Self::SDM, p, ..)?, ssa, p)`；字段与操作数之间的转换由 op 实现 `SdmOp`。
//! `MATCH` 在这里按各行的前缀、opcode、`/digit` 算好。

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, LitStr};

use super::Schema;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Slot {
    Reg,
    Rm,
    Opc,
    Acc,
    Imm,
    Rel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RegField {
    None,
    R,
    Digit(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Plus {
    None,
    R,
    Cc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Imm {
    None,
    Ib,
    Iw,
    Id,
    Io,
    Cb,
    Cd,
}

struct Row {
    size: u8,
    prefix: Vec<u8>,
    w: bool,
    opcode: Vec<u8>,
    plus: Plus,
    reg: RegField,
    imm: Imm,
    en: Vec<Slot>,
}

fn op_en(s: &str) -> Result<Vec<Slot>, String> {
    Ok(match s.trim() {
        "MR" => vec![Slot::Rm, Slot::Reg],
        "RM" => vec![Slot::Reg, Slot::Rm],
        "MI" => vec![Slot::Rm, Slot::Imm],
        "M" => vec![Slot::Rm],
        "I" => vec![Slot::Acc, Slot::Imm],
        "O" => vec![Slot::Opc],
        "OI" => vec![Slot::Opc, Slot::Imm],
        "D" => vec![Slot::Rel],
        "ZO" => vec![],
        e => return Err(format!("mcfmt: 不认识的 Op/En `{e}`")),
    })
}

/// opcode 字节：两位大写十六进制（小写的 `cb` / `cd` 是位移）
fn hex(t: &str) -> Option<u8> {
    (t.len() == 2 && t.bytes().all(|c| c.is_ascii_digit() || (b'A'..=b'F').contains(&c))).then(|| u8::from_str_radix(t, 16).ok()).flatten()
}

fn row(src: &str, default_en: &Option<Vec<Slot>>) -> Result<Row, String> {
    let mut s = src.trim();
    let mut en = default_en.clone();
    if let Some(open) = s.rfind('(') {
        let close = s[open..].find(')').ok_or_else(|| format!("mcfmt: `{src}` 的 `(` 没有闭合"))? + open;
        en = Some(op_en(&s[open + 1..close])?);
        s = s[..open].trim();
    }
    let en = en.ok_or_else(|| format!("mcfmt: `{src}` 没有 Op/En"))?;
    let mut size = 0;
    if let Some((tag, rest)) = s.split_once(':') {
        size = match tag.trim() {
            "8" => 8,
            "16" => 16,
            "32" => 32,
            "64" => 64,
            t => return Err(format!("mcfmt: 位宽 `{t}` 应为 8 / 16 / 32 / 64")),
        };
        s = rest.trim();
    }
    // `B8+ rd` 与 `B8+rd` 同
    let norm = s.replace("+ ", "+");
    let toks: Vec<&str> = norm.split_whitespace().collect();
    let mut r = Row { size, prefix: Vec::new(), w: false, opcode: Vec::new(), plus: Plus::None, reg: RegField::None, imm: Imm::None, en };
    let mut i = 0;
    // 前缀：66 / F2 / F3，后面还跟着 opcode 字节
    while i + 1 < toks.len() && matches!(toks[i], "66" | "F2" | "F3") && hex(toks[i + 1].split('+').next().unwrap_or("")).is_some() {
        r.prefix.push(hex(toks[i]).unwrap_or(0));
        i += 1;
    }
    if toks.get(i) == Some(&"REX.W") {
        r.w = true;
        i += 1;
    }
    while let Some(t) = toks.get(i) {
        let (b, plus) = match t.split_once('+') {
            Some((b, p)) => (b, Some(p)),
            None => (*t, None),
        };
        let Some(b) = hex(b) else { break };
        if r.plus != Plus::None {
            return Err(format!("mcfmt: `{src}`：`+r` / `+cc` 只能在最后一个 opcode 字节上"));
        }
        r.plus = match plus {
            None => Plus::None,
            Some("rb" | "rw" | "rd" | "ro") => Plus::R,
            Some("cc") => Plus::Cc,
            Some(p) => return Err(format!("mcfmt: 不认识的 `+{p}`")),
        };
        if r.plus == Plus::R && b & 7 != 0 || r.plus == Plus::Cc && b & 15 != 0 {
            return Err(format!("mcfmt: `{t}` 的低位应为 0"));
        }
        r.opcode.push(b);
        i += 1;
    }
    if r.opcode.is_empty() || r.opcode.len() > 3 {
        return Err(format!("mcfmt: `{src}` 应有 1..3 个 opcode 字节"));
    }
    for t in &toks[i..] {
        match *t {
            "/r" if r.reg == RegField::None => r.reg = RegField::R,
            d if d.len() == 2 && d.starts_with('/') && r.reg == RegField::None && matches!(d.as_bytes()[1], b'0'..=b'7') => r.reg = RegField::Digit(d.as_bytes()[1] - b'0'),
            "ib" | "iw" | "id" | "io" | "cb" | "cd" if r.imm == Imm::None => {
                r.imm = match *t {
                    "ib" => Imm::Ib,
                    "iw" => Imm::Iw,
                    "id" => Imm::Id,
                    "io" => Imm::Io,
                    "cb" => Imm::Cb,
                    _ => Imm::Cd,
                }
            }
            t => return Err(format!("mcfmt: `{src}` 里不认识 `{t}`")),
        }
    }
    // Op/En 与 Opcode 列须对得上
    let has = |x: Slot| r.en.contains(&x);
    let ok = (r.reg == RegField::R) == has(Slot::Reg)
        && (r.reg != RegField::None) == has(Slot::Rm)
        && (r.plus == Plus::R) == has(Slot::Opc)
        && matches!(r.imm, Imm::Ib | Imm::Iw | Imm::Id | Imm::Io) == has(Slot::Imm)
        && matches!(r.imm, Imm::Cb | Imm::Cd) == has(Slot::Rel);
    if !ok {
        return Err(format!("mcfmt: `{src}` 的 Opcode 列与 Op/En 对不上"));
    }
    Ok(r)
}

/// 一行的 MATCH 模式（不带 REX 一个、带 REX 一个；REX.W 的行只有带的）
fn patterns(r: &Row) -> Vec<(u64, u64)> {
    let mut out = Vec::new();
    for rex in [false, true] {
        if r.w && !rex {
            continue;
        }
        let (mut m, mut v, mut at) = (0u64, 0u64, 0u32);
        let byte = |mask: u8, val: u8, m: &mut u64, v: &mut u64, at: &mut u32| {
            *m |= u64::from(mask) << *at;
            *v |= u64::from(val) << *at;
            *at += 8;
        };
        for &p in &r.prefix {
            byte(0xFF, p, &mut m, &mut v, &mut at);
        }
        if rex {
            byte(0xF8, if r.w { 0x48 } else { 0x40 }, &mut m, &mut v, &mut at);
        }
        let n = r.opcode.len();
        for (i, &o) in r.opcode.iter().enumerate() {
            let mask = match (i + 1 == n, r.plus) {
                (true, Plus::R) => 0xF8,
                (true, Plus::Cc) => 0xF0,
                _ => 0xFF,
            };
            byte(mask, o, &mut m, &mut v, &mut at);
        }
        if let RegField::Digit(d) = r.reg {
            m |= 0x38 << at;
            v |= u64::from(d) << 3 << at;
        }
        out.push((m, v));
    }
    out
}

fn row_tokens(r: &Row) -> TokenStream {
    let (size, w) = (r.size, r.w);
    let (prefix, opcode) = (&r.prefix, &r.opcode);
    let plus = match r.plus {
        Plus::None => quote!(None),
        Plus::R => quote!(R),
        Plus::Cc => quote!(Cc),
    };
    let reg = match r.reg {
        RegField::None => quote!(super::sdm::RegField::None),
        RegField::R => quote!(super::sdm::RegField::R),
        RegField::Digit(d) => quote!(super::sdm::RegField::Digit(#d)),
    };
    let imm = match r.imm {
        Imm::None => quote!(None),
        Imm::Ib => quote!(Ib),
        Imm::Iw => quote!(Iw),
        Imm::Id => quote!(Id),
        Imm::Io => quote!(Io),
        Imm::Cb => quote!(Cb),
        Imm::Cd => quote!(Cd),
    };
    let en = r.en.iter().map(|s| match s {
        Slot::Reg => quote!(super::sdm::Slot::Reg),
        Slot::Rm => quote!(super::sdm::Slot::Rm),
        Slot::Opc => quote!(super::sdm::Slot::Opc),
        Slot::Acc => quote!(super::sdm::Slot::Acc),
        Slot::Imm => quote!(super::sdm::Slot::Imm),
        Slot::Rel => quote!(super::sdm::Slot::Rel),
    });
    quote! {
        super::sdm::Row {
            size: #size,
            prefix: &[#(#prefix),*],
            w: #w,
            opcode: &[#(#opcode),*],
            plus: super::sdm::Plus::#plus,
            reg: #reg,
            imm: super::sdm::ImmKind::#imm,
            en: &[#(#en),*],
        }
    }
}

pub fn expand(s: &Schema, lit: &LitStr, en: &LitStr) -> syn::Result<TokenStream> {
    let err = |m: String| Error::new(lit.span(), format!("{}: {m}", s.op));
    let default_en = Some(op_en(&en.value()).map_err(|m| Error::new(en.span(), m))?);
    let rows = lit.value().split('|').map(|r| row(r, &default_en)).collect::<Result<Vec<_>, _>>().map_err(err)?;
    let mut pats: Vec<(u64, u64)> = Vec::new();
    for r in &rows {
        for p in patterns(r) {
            if !pats.contains(&p) {
                pats.push(p);
            }
        }
    }
    let pats = pats.iter().map(|(m, v)| quote!((#m, #v)));
    let table = rows.iter().map(row_tokens);
    let (ident, op) = (&s.ident, &s.op);
    Ok(quote! {
        impl #ident {
            /// 编码表（SDM 形式的 `mcfmt`）
            pub(super) const SDM: &'static [super::sdm::Row] = &[#(#table),*];
        }

        impl<'a> ::mliruno::format::MCParse<'a> for #ident {
            const MATCH: &'static [(u64, u64)] = &[#(#pats),*];

            fn mc_parse(_ctx: &::mliruno::context::Context, ssa: &mut ::mliruno::format::SsaCfg<'a>, p: &mut ::mliruno::format::McCursor<'_>) -> ::core::result::Result<Self, ::mliruno::format::ParseError> {
                let d = super::sdm::decode(Self::SDM, p, #op)?;
                p.advance(d.len);
                <Self as super::sdm::SdmOp<'a>>::from_sdm(d, ssa, p)
            }
        }

        impl ::mliruno::format::MCPrint for #ident {
            fn mc_print(&self, _ctx: &::mliruno::context::Context, ssa: &::mliruno::format::SsaCfg<'_>, out: &mut ::mliruno::format::McOut) -> ::core::result::Result<(), ::mliruno::format::PrintError> {
                let a = <Self as super::sdm::SdmOp<'_>>::sdm_args(self, ssa)?;
                super::sdm::encode(Self::SDM, &a, out, #op)
            }
        }
    })
}
