//! `x86_table!("op 全名", "编码串")`：Intel SDM 写法的编码串在编译期解析成 x86 方言的编码表常量（`sdm::Table`），写错当场编译报错。
//! `#[mlir::op]` 的不定长 `mcfmt` / `asmfmt`（见 `op/varlen.rs`）也用这里的 [`table`]；直接用宏的是读写手写、只借编码表的 op。
//!
//! Opcode 列是 `|` 分隔的若干行，每行：`[位宽:] Opcode 列 (Op/En)`，例如
//! `"8: 88 /r (MR) | 16: 66 89 /r (MR) | 32: 89 /r (MR) | 64: REX.W 89 /r (MR) | 8: 8A /r (RM)"`。
//!
//! - 位宽 `8` / `16` / `32` / `64`：这一行编码哪个位宽的操作（不写：不分位宽）。
//! - Opcode 列：前缀 `66` / `F2` / `F3`（后面还有 opcode 字节时）、`REX.W`、opcode 字节（两位十六进制，
//!   最后一个可带 `+rb` / `+rw` / `+rd` / `+ro` / `+cc`）、`/r` 或 `/0`..`/7`、`ib` / `iw` / `id` / `io` / `cb` / `cd`。
//! - Op/En：`I`（ALU 表的 AL/AX/EAX/RAX + 立即数）、`O` `OI` `D` `ZO`，
//!   或由 `R`（ModRM.reg）`M`（ModRM.r/m）`V`（VEX.vvvv）`I`（立即数）`L`（imm8 高 4 位的寄存器，`/is4`）
//!   拼成的串（`MR` `RVM` `RVMI` `VMI` …），各字母依次是汇编里各操作数的位置。
//! - VEX / EVEX 的 Opcode 列：`VEX.256.66.0F.WIG 58 /r`、`EVEX.512.0F38.W1 2C /r`、`VEX.LIG.F3.0F.WIG 58 /r`、
//!   `VEX.128.66.0F3A.W0 4A /r /is4`：长度 `128` `256` `512` `L0` `L1` `LZ` `LIG`，隐含前缀 `66` `F2` `F3`（不写为无），
//!   表 `0F` `0F38` `0F3A` `MAP5` `MAP6`，`W0` `W1` `WIG`；之后一个 opcode 字节、`/r` 或 `/digit`、`ib` / `/is4`。
//!
//! Instruction 列 `|` 分隔、与 Opcode 列的行一一对应：
//! `"vaddps xmm1, xmm2, xmm3 | vaddps zmm1 {k1}{z}, zmm2, zmm3 {er}"`。操作数 `xmm` `ymm` `zmm` `k` `r8` `r16`
//! `r32` `r64` `m8`..`m512` `m`（不定宽度）`m512/m32bcst`（可广播）`vm32x` .. `vm64z`（VSIB）`imm8`（后面的编号不论），
//! 修饰 `{k1}` `{z}` `{er}` `{sae}`；行首的 `{vex}`（SDM 的写法，如 AVX-IFMA）表示这行只在汇编写了 `{vex}` 前缀时用。

use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::{Error, LitStr, Token};

// ---- 编码表的各项：变体、字段名同 x86 方言 `sdm.rs` 的同名类型（意思见那里），生成代码按名字写回去 ----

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
enum ImmKind {
    None,
    Ib,
    Iw,
    Id,
    Io,
    Cb,
    Cd,
    IwIb,
    IbIb,
    IwIw,
    IdIw,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Slot {
    Reg,
    Rm,
    Opc,
    Acc,
    Imm,
    Imm2,
    Rel,
    V,
    Is4,
    Fixed,
    Str,
    Moffs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Esc {
    Legacy,
    Vex,
    Evex,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Vx {
    esc: Esc,
    l: Option<u8>,
    pp: u8,
    map: u8,
    w: Option<bool>,
    nd: bool,
    nf: bool,
    scc: Option<u8>,
    u0: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Opnd {
    V(u8),
    K,
    MM,
    T,
    ST,
    R(u8),
    M(u16),
    MB(u16, u8),
    VM(u8, u8),
    Ib,
    I(u8),
    Sys(u8),
    Str(u16, bool),
    Lit(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cc {
    None,
    Sse,
    Avx,
    Pcmp,
    Pcmpu,
    Pcom,
}

const LEGACY: Vx = Vx { esc: Esc::Legacy, l: None, pp: 0, map: 0, w: None, nd: false, nf: false, scc: None, u0: false };
const MASK: u16 = 1;
const ZERO: u16 = 2;
const ER: u16 = 4;
const SAE: u16 = 8;
const FORCE: u16 = 16;
const NE64: u16 = 32;
const ALT: u16 = 64;
const NFASM: u16 = 128;
const REX2: u16 = 256;
const FSIB: u16 = 512;
const A16: u16 = 1024;

// ---- 解析 ----

/// Instruction 列里可写死的操作数（`<cl>`、`<xmm0>`、`<1>` …）
const LITS: [&str; 15] = ["cl", "xmm0", "1", "al", "ax", "eax", "rax", "dx", "st", "es", "cs", "ss", "ds", "fs", "gs"];

/// Instruction 列的一行
struct AsmRow {
    mnemonic: String,
    ops: Vec<Opnd>,
    deco: u16,
}

struct Line {
    size: u8,
    prefix: Vec<u8>,
    w: bool,
    opcode: Vec<u8>,
    plus: Plus,
    reg: RegField,
    imm: ImmKind,
    en: Vec<Slot>,
    vx: Vx,
    is4: bool,
    /// `N.E.`：64 位模式里不能编码（只在 32 位模式用）
    ne64: bool,
    /// `a16`：16 位寻址的行（`enqcmd r16, [m]`）
    a16: bool,
    /// `REX2`：总出 REX2 前缀
    rex2: bool,
    /// 操作数宽度属性（16 位模式里 `66` 的有无据此翻转）：宽度前缀 `16:` / `32:`，或 `o16` / `o32`；0：与宽度无关
    osz: u8,
    /// `disp8*N`：EVEX 位移压缩的倍数（Tuple1 Scalar 这类按元素压缩、与内存宽度不同的）；0：按内存宽度 / 广播元素定
    n: u8,
    /// ModRM 之后的 opcode 后缀字节（3DNow! 的 `0F 0F /r BF`）
    suffix: Option<u8>,
    /// 宽度组（`w8:` / `w16:` / `w32:` / `w64:`，按宽度合并的 op 用）：只限定编码时可选的行，不影响编码本身；0：不分组
    group: u8,
}

fn op_en(s: &str) -> Result<Vec<Slot>, String> {
    Ok(match s.trim() {
        "I" => vec![Slot::Acc, Slot::Imm],
        "O" => vec![Slot::Opc],
        "OI" => vec![Slot::Opc, Slot::Imm],
        "D" => vec![Slot::Rel],
        "ZO" => vec![],
        e => {
            let mut imms = 0;
            e.chars()
            .map(|c| match c {
                'R' => Ok(Slot::Reg),
                'M' => Ok(Slot::Rm),
                'V' => Ok(Slot::V),
                // 第二个立即数写在前面时（`lcall seg, off`：先编偏移再编段）用 `J` 标出
                'J' => Ok(Slot::Imm2),
                'I' => {
                    imms += 1;
                    match imms {
                        1 => Ok(Slot::Imm),
                        2 => Ok(Slot::Imm2),
                        _ => Err(format!("mcfmt: Op/En `{e}` 至多两个立即数")),
                    }
                }
                'L' => Ok(Slot::Is4),
                'F' => Ok(Slot::Fixed),
                'O' => Ok(Slot::Opc),
                'S' => Ok(Slot::Str),
                'A' => Ok(Slot::Moffs),
                _ => Err(format!("mcfmt: 不认识的 Op/En `{e}`")),
            })
            .collect::<Result<Vec<_>, _>>()?
        }
    })
}

/// `VEX.256.66.0F.WIG` / `EVEX.512.0F38.W1`
fn vex_spec(t: &str) -> Result<Vx, String> {
    let mut parts = t.split('.');
    // XOP（AMD）与三字节 VEX 同构：转义字节 8F、opcode 表 08 / 09 / 0A，按 VEX 记
    let (esc, xop) = match parts.next() {
        Some("VEX") => (Esc::Vex, false),
        Some("XOP") => (Esc::Vex, true),
        Some("EVEX") => (Esc::Evex, false),
        _ => return Err(format!("mcfmt: `{t}` 应以 VEX / XOP / EVEX 开头")),
    };
    let mut v = Vx { esc, l: None, pp: 0, map: 0, w: None, nd: false, nf: false, scc: None, u0: false };
    let mut has_l = false;
    for p in parts {
        match p {
            "128" | "L0" | "LZ" => (v.l, has_l) = (Some(0), true),
            "256" | "L1" => (v.l, has_l) = (Some(1), true),
            "512" => (v.l, has_l) = (Some(2), true),
            "LIG" => (v.l, has_l) = (None, true),
            "66" => v.pp = 1,
            "F3" => v.pp = 2,
            "F2" => v.pp = 3,
            "NP" => v.pp = 0,
            "0F" => v.map = 1,
            "0F38" => v.map = 2,
            "0F3A" => v.map = 3,
            "MAP4" if esc == Esc::Evex => v.map = 4,
            "MAP7" => v.map = 7,
            "ND" if esc == Esc::Evex => v.nd = true,
            "NF" if esc == Esc::Evex => v.nf = true,
            "U0" if esc == Esc::Evex => v.u0 = true,
            p if esc == Esc::Evex && p.strip_prefix("SC").and_then(|n| n.parse::<u8>().ok()).is_some_and(|n| n < 16) => v.scc = p[2..].parse().ok(),
            "MAP5" => v.map = 5,
            "MAP6" => v.map = 6,
            "08" | "09" | "0A" if xop => v.map = u8::from_str_radix(p, 16).unwrap_or(0),
            "W0" => v.w = Some(false),
            "W1" => v.w = Some(true),
            "WIG" => v.w = None,
            p => return Err(format!("mcfmt: `{t}` 里不认识 `{p}`")),
        }
    }
    if !has_l || v.map == 0 {
        return Err(format!("mcfmt: `{t}` 缺长度或 opcode 表"));
    }
    // VEX 的表 7：APX / MSR_IMM 的 `rdmsr r64, imm32` 等
    if esc == Esc::Vex && (((v.map > 3) != xop && v.map != 7) || v.l == Some(2)) {
        return Err(format!("mcfmt: `{t}`：VEX 没有这个表 / 长度"));
    }
    Ok(v)
}

/// Instruction 列的一个操作数（`xmm2`、`m512/m32bcst`、`imm8`）
fn asm_opnd(t: &str) -> Result<Opnd, String> {
    let bytes = |m: &str| -> Option<u16> {
        let n: u16 = m.strip_prefix("moffs").or_else(|| m.strip_prefix('m'))?.parse().ok()?;
        matches!(n, 8 | 16 | 32 | 48 | 64 | 80 | 128 | 256 | 512).then_some(n / 8)
    };
    let base = t.trim_end_matches(|c: char| c.is_ascii_digit());
    Ok(match t {
        "imm8" => Opnd::Ib,
        "imm16" => Opnd::I(16),
        "imm32" => Opnd::I(32),
        "imm64" => Opnd::I(64),
        _ if t.starts_with('<') && t.ends_with('>') => {
            let lit = &t[1..t.len() - 1];
            Opnd::Lit(LITS.iter().find(|x| **x == lit).copied().ok_or_else(|| format!("asmfmt: 写死的操作数只能是 {LITS:?} 之一，不是 `{t}`"))?)
        }
        "m" => Opnd::M(0),
        _ if t.len() == 5 && t.starts_with("vm") => {
            let e = match &t[2..4] {
                "32" => 4u8,
                "64" => 8,
                _ => return Err(format!("asmfmt: 不认识的操作数 `{t}`")),
            };
            let l = "xyz".find(&t[4..]).ok_or_else(|| format!("asmfmt: 不认识的操作数 `{t}`"))? as u8;
            Opnd::VM(e, l)
        }
        "r8" | "r16" | "r32" | "r64" => Opnd::R(t[1..].parse().unwrap_or(0)),
        _ if base == "xmm" => Opnd::V(0),
        _ if base == "ymm" => Opnd::V(1),
        _ if base == "zmm" => Opnd::V(2),
        _ if base == "k" => Opnd::K,
        _ if base == "mm" => Opnd::MM,
        _ if base == "tmm" => Opnd::T,
        _ if base == "st" => Opnd::ST,
        "sreg" => Opnd::Sys(0),
        _ if base == "srcidx" || base == "dstidx" => match t[6..].parse::<u16>() {
            Ok(n @ (8 | 16 | 32 | 64)) => Opnd::Str(n / 8, base == "dstidx"),
            _ => return Err(format!("asmfmt: 不认识的操作数 `{t}`")),
        },
        _ if base == "cr" => Opnd::Sys(1),
        _ if base == "dr" => Opnd::Sys(2),
        _ => match t.split_once('/') {
            Some((m, b)) => {
                let (Some(n), Some(e)) = (bytes(m), b.strip_suffix("bcst").and_then(bytes)) else { return Err(format!("asmfmt: 不认识的操作数 `{t}`")) };
                Opnd::MB(n, e as u8)
            }
            None => Opnd::M(bytes(t).ok_or_else(|| format!("asmfmt: 不认识的操作数 `{t}`"))?),
        },
    })
}

/// Instruction 列的一行：`vaddps zmm1 {k1}{z}, zmm2, m512/m32bcst {er}`
fn asm_row(src: &str) -> Result<AsmRow, String> {
    let mut src = src.trim();
    let mut deco = 0;
    // `{nf}`：汇编须写这个伪前缀（不写标志；EVEX.NF 位记在 Opcode 列）
    if let Some(rest) = src.strip_prefix("{nf}") {
        src = rest.trim_start();
        deco |= NFASM;
    }
    if let Some(rest) = src.strip_prefix("{vex}").or_else(|| src.strip_prefix("{evex}")) {
        deco |= FORCE;
        src = rest.trim_start();
    } else if let Some(rest) = src.strip_prefix("{alt}") {
        deco |= ALT;
        src = rest.trim_start();
    }
    let (mut mn, mut rest) = src.split_once(char::is_whitespace).unwrap_or((src, ""));
    // `rep` / `repne` / `lock` 前缀连同后面的助记符算作助记符（SDM 的 `REP MOVS`）
    let joined;
    if matches!(mn, "rep" | "repne" | "lock" | "notrack") {
        let (m2, r2) = rest.trim_start().split_once(char::is_whitespace).unwrap_or((rest.trim_start(), ""));
        joined = format!("{mn} {m2}");
        (mn, rest) = (&joined, r2);
    }
    // APX `ccmp` / `ctest` 的 `{dfv}`：有没有看 Opcode 列的 `SCn`，这里只去掉
    let rest = rest.trim_start().strip_prefix("{dfv}").unwrap_or(rest);
    let mut r = AsmRow { mnemonic: mn.to_ascii_lowercase(), ops: Vec::new(), deco };
    for part in rest.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let mut main = None;
        for tok in part.replace('{', " {").split_whitespace() {
            match tok {
                "{z}" => r.deco |= ZERO,
                "{er}" => r.deco |= ER,
                "{sae}" => r.deco |= SAE,
                t if t.starts_with("{k") && t.ends_with('}') => r.deco |= MASK,
                "sibmem" if main.is_none() => {
                    r.deco |= FSIB;
                    main = Some(Opnd::M(0));
                }
                t if main.is_none() => main = Some(asm_opnd(t)?),
                t => return Err(format!("asmfmt: `{src}` 里多余的 `{t}`")),
            }
        }
        if let Some(o) = main {
            r.ops.push(o);
        }
    }
    Ok(r)
}

/// opcode 字节：两位大写十六进制（小写的 `cb` / `cd` 是位移）
fn hex(t: &str) -> Option<u8> {
    (t.len() == 2 && t.bytes().all(|c| c.is_ascii_digit() || (b'A'..=b'F').contains(&c))).then(|| u8::from_str_radix(t, 16).ok()).flatten()
}

fn row(src: &str) -> Result<Line, String> {
    let mut s = src.trim();
    let mut en = None;
    if let Some(open) = s.rfind('(') {
        let close = s[open..].find(')').ok_or_else(|| format!("mcfmt: `{src}` 的 `(` 没有闭合"))? + open;
        en = Some(op_en(&s[open + 1..close])?);
        s = s[..open].trim();
    }
    let en = en.ok_or_else(|| format!("mcfmt: `{src}` 没有 Op/En"))?;
    let mut group = 0;
    if let Some(rest) = s.strip_prefix('w')
        && let Some((tag, rest)) = rest.split_once(':')
        && let Ok(g) = tag.parse::<u8>()
    {
        if !matches!(g, 8 | 16 | 32 | 64) {
            return Err(format!("mcfmt: 宽度组 `w{tag}` 应为 w8 / w16 / w32 / w64"));
        }
        group = g;
        s = rest.trim();
    }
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
    let legacy = LEGACY;
    let mut r = Line { size, prefix: Vec::new(), w: false, opcode: Vec::new(), plus: Plus::None, reg: RegField::None, imm: ImmKind::None, en, vx: legacy, is4: false, ne64: false, a16: false, rex2: false, suffix: None, osz: if matches!(size, 16 | 32) { size } else { 0 }, n: 0, group };
    let mut i = 0;
    // `67 EVEX....`：地址宽度由寄存器定（APX 的 `enqcmd` / `movdir64b`）；`67` 由内存操作数的 32 位寻址带出
    if toks.first() == Some(&"67") && toks.get(1).is_some_and(|t| t.starts_with("EVEX.")) {
        r.prefix.push(0x67);
        i = 1;
    }
    if toks.get(i).is_some_and(|t| t.starts_with("VEX.") || t.starts_with("XOP.") || t.starts_with("EVEX.")) {
        r.vx = vex_spec(toks[i])?;
        i += 1;
    }
    // 前缀：F0（`lock`）/ 67（地址宽度由寄存器定）/ 66 / F2 / F3，后面还跟着 opcode 字节
    while i + 1 < toks.len() && matches!(toks[i], "F0" | "67" | "66" | "F2" | "F3") && (toks[i + 1] == "REX.W" || hex(toks[i + 1].split('+').next().unwrap_or("")).is_some()) {
        r.prefix.push(hex(toks[i]).unwrap_or(0));
        i += 1;
    }
    if toks.get(i) == Some(&"REX2") {
        r.rex2 = true;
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
    // 至多 3 字节，另加写死的 ModRM（`hreset` 的 `F3 0F 3A F0 C0`）
    if r.opcode.is_empty() || r.opcode.len() > 4 {
        return Err(format!("mcfmt: `{src}` 应有 1..3 个 opcode 字节"));
    }

    for t in &toks[i..] {
        match *t {
            "/r" if r.reg == RegField::None => r.reg = RegField::R,
            "N.E." => r.ne64 = true,
            t if t.starts_with("disp8*") => match t[6..].parse::<u8>() {
                Ok(n) if n.is_power_of_two() && n <= 64 => r.n = n,
                _ => return Err(format!("mcfmt: `{t}` 的倍数应为 1 / 2 / 4 / 8 / 16 / 32 / 64")),
            },
            "a16" => r.a16 = true,
            "o16" => r.osz = 16,
            "o32" => r.osz = 32,
            "/is4" if !r.is4 && r.vx.esc != Esc::Legacy => r.is4 = true,
            // ModRM 之后的 opcode 后缀（3DNow!）：传统编码、`/r` 之后、没有立即数
            x if r.reg == RegField::R && r.vx.esc == Esc::Legacy && r.imm == ImmKind::None && r.suffix.is_none() && x.len() == 2 && hex(x).is_some() => r.suffix = hex(x),
            d if d.len() == 2 && d.starts_with('/') && r.reg == RegField::None && matches!(d.as_bytes()[1], b'0'..=b'7') => r.reg = RegField::Digit(d.as_bytes()[1] - b'0'),
            // 第二个立即数（`enter` 的 `iw ib`、`extrq` 的 `ib ib`）
            "ib" if matches!(r.imm, ImmKind::Iw | ImmKind::Ib) && r.vx.esc == Esc::Legacy => r.imm = if r.imm == ImmKind::Iw { ImmKind::IwIb } else { ImmKind::IbIb },
            // 远调用 / 远跳转：偏移（iw / id）、段（iw）
            "iw" if matches!(r.imm, ImmKind::Iw | ImmKind::Id) && r.vx.esc == Esc::Legacy => r.imm = if r.imm == ImmKind::Iw { ImmKind::IwIw } else { ImmKind::IdIw },
            "ib" | "iw" | "id" | "io" | "cb" | "cd" if r.imm == ImmKind::None => {
                r.imm = match *t {
                    "ib" => ImmKind::Ib,
                    "iw" => ImmKind::Iw,
                    "id" => ImmKind::Id,
                    "io" => ImmKind::Io,
                    "cb" => ImmKind::Cb,
                    _ => ImmKind::Cd,
                }
            }
            t => return Err(format!("mcfmt: `{src}` 里不认识 `{t}`")),
        }
    }
    // Op/En 与 Opcode 列须对得上
    // 不带 ModRM 的只有没有操作数的 VEX 行（`vzeroupper` 的 `VEX.128.0F.WIG 77`）
    let no_modrm_ok = r.vx.esc == Esc::Vex && r.en.is_empty();
    if r.vx.esc != Esc::Legacy && (r.opcode.len() != 1 || r.plus != Plus::None || (r.reg == RegField::None && !no_modrm_ok) || r.w || !(r.prefix.is_empty() || r.prefix == [0x67])) {
        return Err(format!("mcfmt: `{src}`：VEX / EVEX 行应为一个 opcode 字节加 ModRM"));
    }
    if r.is4 {
        if r.imm != ImmKind::None {
            return Err(format!("mcfmt: `{src}`：`/is4` 与 `ib` 只写一个"));
        }
        r.imm = ImmKind::Ib;
    }
    let has = |x: Slot| r.en.contains(&x);
    let ok = (r.reg == RegField::R) == has(Slot::Reg)
        && (r.reg != RegField::None) == has(Slot::Rm)
        && (r.plus == Plus::R) == has(Slot::Opc)
        && (r.vx.esc != Esc::Legacy || !has(Slot::V))
        && r.is4 == has(Slot::Is4)
        && (r.is4 || matches!(r.imm, ImmKind::Ib | ImmKind::Iw | ImmKind::Id | ImmKind::Io | ImmKind::IwIb | ImmKind::IbIb | ImmKind::IwIw | ImmKind::IdIw) == (has(Slot::Imm) || has(Slot::Moffs)))
        && matches!(r.imm, ImmKind::IwIb | ImmKind::IbIb | ImmKind::IwIw | ImmKind::IdIw) == has(Slot::Imm2)
        && !(has(Slot::Imm) && has(Slot::Moffs))
        && matches!(r.imm, ImmKind::Cb | ImmKind::Cd) == has(Slot::Rel);
    if !ok {
        return Err(format!("mcfmt: `{src}` 的 Opcode 列与 Op/En 对不上"));
    }
    Ok(r)
}

/// 逐字节拼 MATCH 模式
fn pack(bytes: &[(u8, u8)]) -> (u64, u64) {
    let (mut m, mut v) = (0u64, 0u64);
    for (i, (mask, val)) in bytes.iter().enumerate() {
        m |= u64::from(*mask) << (8 * i);
        v |= u64::from(*val & *mask) << (8 * i);
    }
    (m, v)
}

/// VEX / EVEX 行的 MATCH 模式；`reg_form`：r/m 是寄存器（ModRM.mod = 3）；`free_l`：L 位另作他用（舍入）
fn vex_patterns(r: &Line, reg_form: bool, free_l: bool) -> Vec<(u64, u64)> {
    let v = r.vx;
    let mut modrm = (0u8, 0u8);
    if let RegField::Digit(d) = r.reg {
        modrm = (0x38, d << 3);
    }
    if reg_form {
        modrm = (modrm.0 | 0xC0, modrm.1 | 0xC0);
    }
    let (lmask, lval) = match v.l {
        Some(l) => (1u8, l),
        None => (0, 0),
    };
    let (wmask, wval) = match v.w {
        Some(w) => (0x80u8, u8::from(w) << 7),
        None => (0, 0),
    };
    let op = (0xFF, r.opcode[0]);
    match v.esc {
        Esc::Evex => {
            let (l2m, l2v) = if free_l || lmask == 0 { (0, 0) } else { (0x60, lval << 5) };
            // P0 第 3 位是 APX 的 B4，不约束；P1 第 2 位：寄存器形式为 1；内存形式是 APX 的 X̄4（变址第 4 位），不约束
            let (um, uv) = if reg_form { (0x07, if v.u0 { 0 } else { 0x04 }) } else { (0x03, 0) };
            vec![pack(&[(0xFF, 0x62), (0x07, v.map), (um | wmask, uv | v.pp | wval), (l2m, l2v), op, modrm])]
        }
        _ => {
            let mut out = Vec::new();
            if v.map == 1 && v.w != Some(true) {
                out.push(pack(&[(0xFF, 0xC5), (0x03 | lmask << 2, v.pp | lval << 2), op, modrm]));
            }
            let esc = if v.map >= 8 { 0x8F } else { 0xC4 };
            out.push(pack(&[(0xFF, esc), (0x1F, v.map), (0x03 | lmask << 2 | wmask, v.pp | lval << 2 | wval), op, modrm]));
            out
        }
    }
}

/// 一行的 MATCH 模式（不带 REX 一个、带 REX 一个；REX.W 的行只有带的）
fn patterns(r: &Line, asm: Option<&AsmRow>) -> Vec<(u64, u64)> {
    let reg_form = asm.is_some_and(|a| {
        r.en.iter().position(|s| *s == Slot::Rm).and_then(|i| a.ops.get(i)).is_some_and(|o| matches!(o, Opnd::V(_) | Opnd::K | Opnd::MM | Opnd::T | Opnd::ST | Opnd::R(_)))
    });
    if r.vx.esc != Esc::Legacy {
        return vex_patterns(r, reg_form, asm.is_some_and(|a| a.deco & (ER | SAE) != 0));
    }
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
        if reg_form && at < 64 {
            m |= 0xC0 << at;
            v |= 0xC0 << at;
        }
        out.push((m, v));
    }
    out
}

/// SSE / AVX 比较谓词（下标即立即数），与 x86 方言的 `sdm::Cc` 一致
const FP_CC: [&str; 32] = [
    "eq", "lt", "le", "unord", "neq", "nlt", "nle", "ord", "eq_uq", "nge", "ngt", "false", "neq_oq", "ge", "gt", "true", "eq_os", "lt_oq",
    "le_oq", "unord_s", "neq_us", "nlt_uq", "nle_uq", "ord_s", "eq_us", "nge_uq", "ngt_uq", "false_os", "neq_os", "ge_oq", "gt_oq", "true_us",
];
/// SSE / AVX 比较谓词的另一种写法（立即数）
const FP_CC_ALT: [(&str, u8); 14] = [
    ("eq_oq", 0), ("lt_os", 1), ("le_os", 2), ("unord_q", 3), ("neq_uq", 4), ("nlt_us", 5), ("nle_us", 6), ("ord_q", 7),
    ("nge_us", 9), ("ngt_us", 10), ("false_oq", 11), ("ge_os", 13), ("gt_os", 14), ("true_uq", 15),
];

/// 立即数是比较谓词、可写进助记符的行：（`sdm::Cc` 的变体，前缀，各谓词名）。照 LLVM 的 X86AsmParser
fn cc_alias(r: &Line, mnemonic: &str) -> Option<(Cc, &'static str, Vec<&'static str>)> {
    if !r.en.contains(&Slot::Imm) {
        return None;
    }
    let fp = |limit: u8| FP_CC.iter().enumerate().filter(|(i, _)| (*i as u8) < limit).map(|(_, n)| *n).chain(FP_CC_ALT.iter().filter(|(_, v)| *v < limit).map(|(n, _)| *n)).collect::<Vec<_>>();
    let one = ["b", "w", "d", "q"];
    let two = ["ub", "uw", "ud", "uq"];
    if let Some(sfx) = mnemonic.strip_prefix("vcmp") && ["ps", "pd", "ss", "sd", "ph", "sh", "bf16"].contains(&sfx) {
        return Some((Cc::Avx, "vcmp", fp(32)));
    }
    if let Some(sfx) = mnemonic.strip_prefix("cmp") && ["ps", "pd", "ss", "sd"].contains(&sfx) {
        return Some((Cc::Sse, "cmp", fp(8)));
    }
    if let Some(sfx) = mnemonic.strip_prefix("vpcmp") {
        if one.contains(&sfx) {
            return Some((Cc::Pcmp, "vpcmp", vec!["lt", "le", "neq", "nlt", "nle"]));
        }
        if two.contains(&sfx) {
            return Some((Cc::Pcmpu, "vpcmp", vec!["eq", "lt", "le", "neq", "nlt", "nle"]));
        }
    }
    if let Some(sfx) = mnemonic.strip_prefix("vpcom") && (one.contains(&sfx) || two.contains(&sfx)) {
        return Some((Cc::Pcom, "vpcom", vec!["lt", "le", "gt", "ge", "eq", "neq", "false", "true"]));
    }
    None
}

/// 解析好的一行，字段同 `sdm::Row`
#[derive(Debug)]
struct Row {
    size: u8,
    prefix: Vec<u8>,
    w: bool,
    opcode: Vec<u8>,
    plus: Plus,
    reg: RegField,
    imm: ImmKind,
    en: Vec<Slot>,
    vx: Vx,
    mnemonic: String,
    ops: Vec<Opnd>,
    deco: u16,
    osz: u8,
    n: u8,
    cc: Cc,
    suffix: Option<u8>,
    group: u8,
}

/// 一个 op 的编码表：各行、机器码匹配模式（去重、按行序）、汇编助记符（含比较谓词别名；没有 Instruction 列时为空）
pub struct Table {
    rows: Vec<Row>,
    patterns: Vec<(u64, u64)>,
    mnemonics: Vec<String>,
}

fn row_buf(r: &Line, asm: Option<&AsmRow>) -> Row {
    let (mnemonic, deco) = asm.map_or((String::new(), 0), |a| (a.mnemonic.clone(), a.deco));
    let deco = deco | if r.ne64 { NE64 } else { 0 } | if r.rex2 { REX2 } else { 0 } | if r.a16 { A16 } else { 0 };
    let cc = cc_alias(r, &mnemonic).map_or(Cc::None, |c| c.0);
    Row {
        size: r.size,
        prefix: r.prefix.clone(),
        w: r.w,
        opcode: r.opcode.clone(),
        plus: r.plus,
        reg: r.reg,
        imm: r.imm,
        en: r.en.clone(),
        vx: r.vx,
        mnemonic,
        ops: asm.map(|a| a.ops.clone()).unwrap_or_default(),
        deco,
        osz: r.osz,
        n: r.n,
        cc,
        suffix: r.suffix,
        group: r.group,
    }
}

impl Table {
    /// op `op` 的 Opcode 列 `mc` 与 Instruction 列 `asm`；报错带 op 名
    pub fn parse(op: &str, mc: &str, asm: Option<&str>) -> Result<Self, String> {
    let mut lines = mc.split('|').map(row).collect::<Result<Vec<_>, _>>().map_err(|m| format!("{op}: {m}"))?;
    let asm_rows = match asm {
        Some(a) => {
            let v = a.split('|').map(asm_row).collect::<Result<Vec<_>, _>>().map_err(|m| format!("{op}: {m}"))?;
            if v.len() != lines.len() {
                return Err(format!("{op}: asmfmt 有 {} 行，mcfmt 有 {} 行", v.len(), lines.len()));
            }
            for (r, x) in lines.iter_mut().zip(&v) {
                // Instruction 列只有一个立即数（`push imm32`、`int imm8`）时 Op/En 的 `I` 就是这个立即数，不带累加器
                if r.en == [Slot::Acc, Slot::Imm] && x.ops.len() == 1 {
                    r.en = vec![Slot::Imm];
                }
                if r.en.len() != x.ops.len() {
                    return Err(format!("{op}: `{}` 有 {} 个操作数，Op/En 有 {} 个", x.mnemonic, x.ops.len(), r.en.len()));
                }
            }
            Some(v)
        }
        None => None,
    };
    let asm_of = |i: usize| asm_rows.as_ref().map(|v| &v[i]);
    let mut pats: Vec<(u64, u64)> = Vec::new();
    for (i, r) in lines.iter().enumerate() {
        for p in patterns(r, asm_of(i)) {
            if !pats.contains(&p) {
                pats.push(p);
            }
        }
    }
    let mut mnemonics: Vec<String> = Vec::new();
    if let Some(asm_rows) = &asm_rows {
        for (r, a) in lines.iter().zip(asm_rows) {
            // 汇编按第一个词（`rep`）查 op
            let mut names = vec![String::from(a.mnemonic.split(' ').next().unwrap_or(""))];
            if let Some((_, pre, cc)) = cc_alias(r, &a.mnemonic) {
                let sfx = &a.mnemonic[pre.len()..];
                names.extend(cc.iter().map(|c| format!("{pre}{c}{sfx}")));
            }
            for m in names {
                if !mnemonics.contains(&m) {
                    mnemonics.push(m);
                }
            }
        }
    }
        let rows = lines.iter().enumerate().map(|(i, r)| row_buf(r, asm_of(i))).collect();
        Ok(Self { rows, patterns: pats, mnemonics })
    }

    /// 匹配模式的常量：`&[(掩码, 固定位), ..]`
    pub fn patterns(&self) -> TokenStream {
        let (m, v): (Vec<u64>, Vec<u64>) = self.patterns.iter().copied().unzip();
        quote!(&[#((#m, #v)),*])
    }

    /// 助记符的常量
    pub fn mnemonics(&self) -> TokenStream {
        let m = &self.mnemonics;
        quote!(&[#(#m),*])
    }

    /// 各行的常量 `&[sdm::Row { .. }, ..]`：只写与 `Row::EMPTY` 不同的字段。`sdm` 是 x86 方言的 `sdm` 模块，由用的地方引入
    pub fn rows(&self) -> TokenStream {
        let rows = self.rows.iter().map(Row::tokens);
        quote!(&[#(#rows),*])
    }
}

impl Row {
    fn tokens(&self) -> TokenStream {
        let mut f = TokenStream::new();
        let (size, deco, osz, n, group) = (self.size, self.deco, self.osz, self.n, self.group);
        for (name, v) in [("size", size), ("osz", osz), ("n", n), ("group", group)] {
            if v != 0 {
                let name = format_ident!("{name}");
                f.extend(quote!(#name: #v,));
            }
        }
        if deco != 0 {
            f.extend(quote!(deco: #deco,));
        }
        if self.w {
            f.extend(quote!(w: true,));
        }
        let (prefix, opcode) = (&self.prefix, &self.opcode);
        if !prefix.is_empty() {
            f.extend(quote!(prefix: &[#(#prefix),*],));
        }
        f.extend(quote!(opcode: &[#(#opcode),*],));
        if self.plus != Plus::None {
            let v = variant(self.plus);
            f.extend(quote!(plus: sdm::Plus::#v,));
        }
        match self.reg {
            RegField::None => {}
            RegField::R => f.extend(quote!(reg: sdm::RegField::R,)),
            RegField::Digit(d) => f.extend(quote!(reg: sdm::RegField::Digit(#d),)),
        }
        if self.imm != ImmKind::None {
            let v = variant(self.imm);
            f.extend(quote!(imm: sdm::ImmKind::#v,));
        }
        if !self.en.is_empty() {
            let v = self.en.iter().map(|s| variant(s));
            f.extend(quote!(en: &[#(sdm::Slot::#v),*],));
        }
        if self.vx != LEGACY {
            f.extend(self.vx.tokens());
        }
        if !self.mnemonic.is_empty() {
            let m = &self.mnemonic;
            f.extend(quote!(mnemonic: #m,));
        }
        if !self.ops.is_empty() {
            let v = self.ops.iter().map(|o| o.tokens());
            f.extend(quote!(ops: &[#(#v),*],));
        }
        if self.cc != Cc::None {
            let v = variant(self.cc);
            f.extend(quote!(cc: sdm::Cc::#v,));
        }
        if let Some(b) = self.suffix {
            f.extend(quote!(suffix: ::core::option::Option::Some(#b),));
        }
        quote!(sdm::Row { #f ..sdm::Row::EMPTY })
    }
}

/// 不带数据的变体的名字
fn variant(x: impl core::fmt::Debug) -> Ident {
    format_ident!("{}", format!("{x:?}"))
}

/// `Some(x)` / `None` 的写法
fn option<T: quote::ToTokens>(x: Option<T>) -> TokenStream {
    match x {
        Some(x) => quote!(::core::option::Option::Some(#x)),
        None => quote!(::core::option::Option::None),
    }
}

impl Vx {
    fn tokens(&self) -> TokenStream {
        let esc = variant(self.esc);
        let (l, w, scc) = (option(self.l), option(self.w), option(self.scc));
        let (pp, map, nd, nf, u0) = (self.pp, self.map, self.nd, self.nf, self.u0);
        quote!(vx: sdm::Vx { esc: sdm::Esc::#esc, l: #l, pp: #pp, map: #map, w: #w, nd: #nd, nf: #nf, scc: #scc, u0: #u0 },)
    }
}

impl Opnd {
    fn tokens(&self) -> TokenStream {
        match *self {
            Opnd::V(a) => quote!(sdm::Opnd::V(#a)),
            Opnd::R(a) => quote!(sdm::Opnd::R(#a)),
            Opnd::I(a) => quote!(sdm::Opnd::I(#a)),
            Opnd::Sys(a) => quote!(sdm::Opnd::Sys(#a)),
            Opnd::M(a) => quote!(sdm::Opnd::M(#a)),
            Opnd::MB(a, b) => quote!(sdm::Opnd::MB(#a, #b)),
            Opnd::VM(a, b) => quote!(sdm::Opnd::VM(#a, #b)),
            Opnd::Str(a, b) => quote!(sdm::Opnd::Str(#a, #b)),
            Opnd::Lit(a) => quote!(sdm::Opnd::Lit(#a)),
            o => {
                let v = variant(o);
                quote!(sdm::Opnd::#v)
            }
        }
    }
}

pub fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let args = Punctuated::<LitStr, Token![,]>::parse_terminated.parse2(input)?;
    let (Some(op), Some(mc), 2) = (args.first(), args.last(), args.len()) else {
        return Err(Error::new(proc_macro2::Span::call_site(), "写法：x86_table!(\"op 全名\", \"编码串\")"));
    };
    let t = Table::parse(&op.value(), &mc.value(), None).map_err(|m| Error::new(mc.span(), m))?;
    let (rows, patterns) = (t.rows(), t.patterns());
    Ok(quote!(sdm::Table { op: #op, rows: #rows, patterns: #patterns }))
}

#[cfg(test)]
mod tests {
    use super::Table;

    fn parse(mc: &str, asm: Option<&str>) -> Result<Table, String> {
        Table::parse("x86.t", mc, asm)
    }

    /// 同一个编码串得出匹配模式与助记符：不带 / 带 REX 各一个，比较谓词的别名也算助记符
    #[test]
    fn patterns_and_mnemonics() {
        let t = parse("01 /r (MR)", Some("add r32, r32")).unwrap();
        assert_eq!((t.patterns, t.mnemonics), (vec![(0xC0FF, 0xC001), (0xC0FFF8, 0xC00140)], vec!["add".to_string()]));
        let t = parse("0F C2 /r ib (RMI)", Some("cmpps xmm1, xmm2, imm8")).unwrap();
        assert!(t.mnemonics.contains(&"cmpps".into()) && t.mnemonics.contains(&"cmpeqps".into()) && !t.mnemonics.contains(&"cmpeq_uqps".into()));
    }

    /// 写错的编码串报错，带 op 名
    #[test]
    fn bad_encodings() {
        for (mc, asm) in [
            ("01 /r", None),
            ("01 /r (M)", None),
            ("0F ZZ (ZO)", None),
            ("VEX.128.66 58 /r (RM)", None),
            ("B9+rd (O)", None),
            ("01 /r (MR)", Some("add r32")),
            ("01 /r (MR)", Some("add r32, foo")),
            ("01 /r (MR) | 03 /r (RM)", Some("add r32, r32")),
        ] {
            assert!(parse(mc, asm).err().is_some_and(|e| e.starts_with("x86.t: ")), "{mc} {asm:?}");
        }
    }
}
