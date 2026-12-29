//! ELF 写出的单元测试：各架构写出的 `.o` 用下面的小读取器读回，逐项对照 llvm-mc（LLVM 23）对同一段汇编
//! 生成的目标文件（符号、重定位类型 / 偏移 / addend、代码字节）。
//! 设置环境变量 `MLIRTARGET_DUMP=<目录>` 时把写出的文件留在那里，便于用 llvm-objdump 查看。


use mlirformat::FixupKind;
use mlirformat::dialects::x86::X86Fixups;
use mlirformat::dialects::riscv::RiscvFixups;
use super::{Aarch64, ElfArch, ElfWriter, I386, Riscv, X86_64};
use crate::{Binding, Memory, Module, Object, Reloc, RelocTarget, SectionKind, SymbolKind};

/// 读回的目标文件
#[derive(Debug, Default)]
struct Elf {
    class64: bool,
    machine: u16,
    flags: u32,
    text: Vec<u8>,
    sections: Vec<String>,
    /// (名字, 绑定, 类型, 所在节名, 值, 大小)
    symbols: Vec<(String, u8, u8, String, u64, u64)>,
    /// (偏移, 类型, 符号名, addend)
    relocs: Vec<(u64, u32, String, i64)>,
    first_global: u32,
}

fn rd(d: &[u8], at: usize, n: usize) -> u64 {
    let mut v = 0u64;
    for i in (0..n).rev() {
        v = v << 8 | u64::from(d[at + i]);
    }
    v
}

fn cstr(d: &[u8], at: usize) -> String {
    let end = d[at..].iter().position(|&b| b == 0).unwrap() + at;
    String::from_utf8(d[at..end].to_vec()).unwrap()
}

/// 只读小端
fn read(d: &[u8]) -> Elf {
    assert_eq!(&d[..4], b"\x7FELF");
    assert_eq!(d[5], 1, "小端");
    let c64 = d[4] == 2;
    let w = if c64 { 8 } else { 4 };
    let mut e = Elf {
        class64: c64,
        machine: rd(d, 18, 2) as u16,
        ..Elf::default()
    };
    assert_eq!(rd(d, 16, 2), 1, "ET_REL");
    let (shoff, flags_at, shnum_at) = if c64 { (rd(d, 0x28, 8) as usize, 0x30, 0x3C) } else { (rd(d, 0x20, 4) as usize, 0x24, 0x30) };
    e.flags = rd(d, flags_at, 4) as u32;
    let shentsize = rd(d, shnum_at - 2, 2) as usize;
    let shnum = rd(d, shnum_at, 2) as usize;
    let shstrndx = rd(d, shnum_at + 2, 2) as usize;
    // (名字偏移, 类型, 偏移, 大小, link, info, entsize)
    let sh: Vec<(usize, u32, usize, usize, u32, u32, usize)> = (0..shnum)
        .map(|i| {
            let b = shoff + i * shentsize;
            let f = |k: usize| rd(d, b + 8 + k * w, w) as usize; // flags, addr, offset, size
            let after = b + 8 + 4 * w;
            (
                rd(d, b, 4) as usize,
                rd(d, b + 4, 4) as u32,
                f(2),
                f(3),
                rd(d, after, 4) as u32,
                rd(d, after + 4, 4) as u32,
                rd(d, after + 8 + w, w) as usize,
            )
        })
        .collect();
    let shstr = sh[shstrndx].2;
    e.sections = sh.iter().map(|s| cstr(d, shstr + s.0)).collect();
    let text = e.sections.iter().position(|n| n == ".text").unwrap();
    e.text = d[sh[text].2..sh[text].2 + sh[text].3].to_vec();
    let symtab = sh.iter().position(|s| s.1 == 2).unwrap();
    e.first_global = sh[symtab].5;
    let strtab = sh[sh[symtab].4 as usize].2;
    let names: Vec<String> = (0..sh[symtab].3 / sh[symtab].6)
        .map(|i| {
            let b = sh[symtab].2 + i * sh[symtab].6;
            let (info, shndx, value, size) = if c64 {
                (d[b + 4], rd(d, b + 6, 2), rd(d, b + 8, 8), rd(d, b + 16, 8))
            } else {
                (d[b + 12], rd(d, b + 14, 2), rd(d, b + 4, 4), rd(d, b + 8, 4))
            };
            let name = cstr(d, strtab + rd(d, b, 4) as usize);
            let sec = if shndx == 0 { String::new() } else { e.sections[shndx as usize].clone() };
            if i > 0 {
                e.symbols.push((name.clone(), info >> 4, info & 15, sec, value, size));
            }
            name
        })
        .collect();
    for s in sh.iter().filter(|s| s.1 == 4 || s.1 == 9) {
        for i in 0..s.3 / s.6 {
            let b = s.2 + i * s.6;
            let off = rd(d, b, w);
            let info = rd(d, b + w, w);
            let (sym, ty) = if c64 { (info >> 32, info as u32) } else { (info >> 8, (info & 0xFF) as u32) };
            let addend = if s.1 == 4 { if c64 { rd(d, b + 16, 8) as i64 } else { rd(d, b + 8, 4) as i32 as i64 } } else { 0 };
            e.relocs.push((off, ty, names[sym as usize].clone(), addend));
        }
    }
    e
}

fn write(arch: impl ElfArch + 'static, obj: &Object, dump: &str) -> Elf {
    let mut out = Memory::new();
    ElfWriter::new(arch).write(obj, &mut out).unwrap();
    let bytes = out.into_bytes();
    if let Ok(dir) = std::env::var("MLIRTARGET_DUMP") {
        std::fs::write(format!("{dir}/{dump}.o"), &bytes).unwrap();
    }
    read(&bytes)
}

fn reloc(insn: u64, len: u32, at: u32, fixup: FixupKind, target: RelocTarget, addend: i64) -> Reloc {
    Reloc { insn, len, at, fixup, target, addend }
}

/// 局部符号都排在全局符号前面，`sh_info` 指向第一个全局符号
fn check_order(e: &Elf) {
    // 下标含空符号；没有全局符号时为符号总数
    let first = e.symbols.iter().position(|s| s.1 != 0).map_or(e.symbols.len() + 1, |i| i + 1);
    assert_eq!(e.first_global as usize, first);
    assert!(e.symbols[first - 1..].iter().all(|s| s.1 != 0));
}

/// aarch64：走完整流程（汇编读进 func.func → print_mc → Object → ELF）
#[test]
fn aarch64_from_module() {
    use mlircontext::{At, Context, ControlFlowGraph, StaticSingleAssignment};
    use mlirformat::dialects::aarch64::Aarch64 as Isa;
    use mlirformat::dialects::func::{FuncDialect, FuncOp};
    use mlirformat::{Dialect, Dialects};

    let mut ds = Dialects::new();
    ds.add(Isa::default());
    let mut f = FuncDialect::default();
    f.register_op::<FuncOp>();
    ds.add(f);
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let top = ssa.cfg().top();
    for (name, vis, src) in [
        ("f", None, Some("bl ext\nadrp x0, sym\nadd x0, x0, :lo12:sym\nldr x1, [x0, :lo12:sym]\nret\n")),
        ("g", Some("private"), Some("bl f\nret\n")),
        ("ext", None, None),
    ] {
        let func = FuncOp {
            sym_name: name.into(),
            sym_visibility: vis.map(Into::into),
            ..FuncOp::default()
        };
        let op = ds.create_op(&mut ssa, &func, At::End(top));
        if let Some(src) = src {
            let r = ssa.op(op).regions()[0];
            ds.parse_asm("aarch64", &ctx, &mut ssa, r, src).unwrap();
        }
    }
    let obj = crate::ObjectBuilder::new().build(&crate::test_exec(), Module { dialects: &ds, ctx: &ctx, ssa: &ssa, body: top }, &Aarch64::new().layout()).unwrap();
    let e = write(Aarch64::new(), &obj, "aarch64");
    assert!(e.class64);
    assert_eq!((e.machine, e.flags), (183, 0));
    // 与 llvm-mc 相同的编码（地址字段为 0）；函数起点 16 字节对齐（同 LLVM），f 的 20 字节之后填 12 字节 0，g 从 32 开始
    let want: [u32; 10] = [0x9400_0000, 0x9000_0000, 0x9100_0000, 0xF940_0001, 0xD65F_03C0, 0, 0, 0, 0x9400_0000, 0xD65F_03C0];
    assert_eq!(e.text, want.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<_>>());
    check_order(&e);
    assert!(e.symbols.contains(&("g".into(), 0, 2, ".text".into(), 32, 8)));
    assert!(e.symbols.contains(&("f".into(), 1, 2, ".text".into(), 0, 20)));
    assert!(e.symbols.contains(&("ext".into(), 1, 0, String::new(), 0, 0)));
    assert!(e.symbols.contains(&("sym".into(), 1, 0, String::new(), 0, 0)));
    // R_AARCH64_CALL26 / ADR_PREL_PG_HI21 / ADD_ABS_LO12_NC / LDST64_ABS_LO12_NC；g 里的 bl f 也是重定位
    let want = [(0, 283, "ext", 0), (4, 275, "sym", 0), (8, 277, "sym", 0), (12, 286, "sym", 0), (32, 283, "f", 0)];
    assert_eq!(e.relocs, want.map(|(o, t, s, a)| (o, t, s.to_string(), a)));
    assert!(e.sections.iter().any(|s| s == ".note.GNU-stack"));
}

/// x86-64：`call ext` / `mov eax, [rip + sym]` / `movabs rax, sym2` / `jmp ext`（PC 相对的 addend 减去字段到指令末尾的距离）
#[test]
fn x86_64() {
    let mut o = Object::new();
    let t = o.add_section(".text", SectionKind::Text, 16);
    let code = [0xE8, 0, 0, 0, 0, 0x8B, 0x05, 0, 0, 0, 0, 0x48, 0xB8, 0, 0, 0, 0, 0, 0, 0, 0, 0xE9, 0, 0, 0, 0];
    o.append(t, &code, 16, 0x90);
    o.define("f", t, 0, 26, Binding::Global, SymbolKind::Func);
    let (ext, sym, sym2) = (o.symbol("ext"), o.symbol("sym"), o.symbol("sym2"));
    for r in [
        reloc(0, 5, 1, X86Fixups::PLT32, RelocTarget::Symbol(ext), 0),
        reloc(5, 6, 2, X86Fixups::REL32, RelocTarget::Symbol(sym), 0),
        reloc(11, 10, 2, X86Fixups::ABS64, RelocTarget::Symbol(sym2), 0),
        reloc(21, 5, 1, X86Fixups::PLT32, RelocTarget::Symbol(ext), 0),
    ] {
        o.add_reloc(t, r);
    }
    let e = write(X86_64, &o, "x86_64");
    assert!(e.class64);
    assert_eq!(e.machine, 62);
    assert_eq!(e.text, code);
    check_order(&e);
    // R_X86_64_PLT32 ext-4 / PC32 sym-4 / 64 sym2 / PLT32 ext-4
    let want = [(1, 4, "ext", -4), (7, 2, "sym", -4), (13, 1, "sym2", 0), (22, 4, "ext", -4)];
    assert_eq!(e.relocs, want.map(|(o, t, s, a)| (o, t, s.to_string(), a)));
}

/// i386：REL 格式，addend 写进节内容（`call ext` 的字段里是 -4）
#[test]
fn i386_rel() {
    let mut o = Object::new();
    let t = o.add_section(".text", SectionKind::Text, 16);
    o.append(t, &[0xE8, 0, 0, 0, 0], 16, 0x90);
    o.define("f", t, 0, 5, Binding::Global, SymbolKind::Func);
    let ext = o.symbol("ext");
    o.add_reloc(t, reloc(0, 5, 1, X86Fixups::REL32, RelocTarget::Symbol(ext), 0));
    let e = write(I386, &o, "i386");
    assert!(!e.class64);
    assert_eq!(e.machine, 3);
    assert_eq!(e.text, [0xE8, 0xFC, 0xFF, 0xFF, 0xFF]);
    assert!(e.sections.iter().any(|s| s == ".rel.text"));
    assert_eq!(e.relocs, [(1, 2, "ext".to_string(), 0)]);
}

/// RISC-V（rv64gc）：`call ext`、`auipc` / `addi` 的 pcrel 一对；`pcrel_lo12_i` 指向 `auipc` 处生成的局部标签
#[test]
fn riscv64() {
    let build = || {
        let mut o = Object::new();
        let t = o.add_section(".text", SectionKind::Text, 2);
        let code = [0x97, 0, 0, 0, 0xE7, 0x80, 0, 0, 0x17, 0x05, 0, 0, 0x13, 0x05, 0x05, 0, 0x82, 0x80];
        o.append(t, &code, 2, 0);
        o.define("f", t, 0, 18, Binding::Global, SymbolKind::Func);
        let (ext, sym) = (o.symbol("ext"), o.symbol("sym"));
        o.add_reloc(t, reloc(0, 8, 0, RiscvFixups::CALL, RelocTarget::Symbol(ext), 0));
        o.add_reloc(t, reloc(8, 4, 0, RiscvFixups::PCREL_HI20, RelocTarget::Symbol(sym), 0));
        o.add_reloc(t, reloc(12, 4, 0, RiscvFixups::PCREL_LO12_I, RelocTarget::Here(t, 8), 0));
        (o, code)
    };
    let (o, code) = build();
    let e = write(Riscv::rv64gc(), &o, "riscv64");
    assert!(e.class64);
    assert_eq!((e.machine, e.flags), (243, 0x5));
    assert_eq!(e.text, code);
    check_order(&e);
    // 标签：局部、无类型、位于 auipc
    assert!(e.symbols.iter().any(|s| s.0.starts_with(".L") && s.1 == 0 && s.4 == 8));
    let label = e.symbols.iter().find(|s| s.0.starts_with(".L")).unwrap().0.clone();
    // R_RISCV_CALL_PLT / PCREL_HI20 / PCREL_LO12_I
    assert_eq!(e.relocs, [(0, 19, "ext".to_string(), 0), (8, 23, "sym".to_string(), 0), (12, 24, label.clone(), 0)]);
    // 开松弛：每条后面跟一条 R_RISCV_RELAX（符号为空）
    let e = write(Riscv::rv64gc().relax(true), &o, "riscv64_relax");
    let types: Vec<(u64, u32)> = e.relocs.iter().map(|r| (r.0, r.1)).collect();
    assert_eq!(types, [(0, 19), (0, 51), (8, 23), (8, 51), (12, 24), (12, 51)]);
    assert!(e.relocs.iter().filter(|r| r.1 == 51).all(|r| r.2.is_empty()));
}

/// RV32：ELFCLASS32
#[test]
fn riscv32_class() {
    let mut o = Object::new();
    let t = o.add_section(".text", SectionKind::Text, 4);
    o.append(t, &[0x67, 0x80, 0, 0], 4, 0);
    o.define("f", t, 0, 4, Binding::Global, SymbolKind::Func);
    let e = write(Riscv::rv32(0), &o, "riscv32");
    assert!(!e.class64);
    assert_eq!(e.symbols, [("$xrv32i2p1".to_string(), 0, 0, ".text".to_string(), 0, 0), ("f".to_string(), 1, 2, ".text".to_string(), 0, 4)]);
}

/// 不认识的 fixup 报错
#[test]
fn unknown_fixup() {
    let mut o = Object::new();
    let t = o.add_section(".text", SectionKind::Text, 4);
    o.append(t, &[0; 4], 4, 0);
    let s = o.symbol("x");
    o.add_reloc(t, reloc(0, 4, 0, FixupKind(0xFEFF), RelocTarget::Symbol(s), 0));
    assert!(ElfWriter::new(Aarch64::new()).write(&o, &mut Memory::new()).is_err());
}

/// 映射符号：与 llvm-mc 相同——aarch64 代码 `$x`、数据（含 .bss）`$d`；RISC-V 代码 `$x<ISA 串>`；x86 没有；空节不生成
#[test]
fn mapping_symbols() {
    let build = || {
        let mut o = Object::new();
        let t = o.add_section(".text", SectionKind::Text, 4);
        o.append(t, &[0xC0, 0x03, 0x5F, 0xD6], 4, 0);
        let d = o.add_section(".data", SectionKind::Data, 4);
        o.append(d, &[1, 0, 0, 0], 4, 0);
        let b = o.add_section(".bss", SectionKind::Bss, 4);
        o.reserve(b, 4, 4);
        o.add_section(".rodata", SectionKind::ReadOnly, 1);
        o
    };
    let maps = |e: &Elf| -> Vec<(String, String)> { e.symbols.iter().filter(|s| s.0.starts_with('$')).map(|s| (s.0.clone(), s.3.clone())).collect() };
    let pairs = |v: &[(&str, &str)]| -> Vec<(String, String)> { v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() };
    let e = write(Aarch64::new(), &build(), "map_aarch64");
    assert_eq!(maps(&e), pairs(&[("$x", ".text"), ("$d", ".data"), ("$d", ".bss")]));
    assert!(e.symbols.iter().filter(|s| s.0.starts_with('$')).all(|s| s.1 == 0 && s.2 == 0 && s.4 == 0));
    check_order(&e);
    let e = write(Riscv::rv64(Riscv::RVC), &build(), "map_rv64c");
    assert_eq!(maps(&e)[0], ("$xrv64i2p1_c2p0_zca1p0".to_string(), ".text".to_string()));
    let e = write(Riscv::rv64gc(), &build(), "map_rv64gc");
    assert_eq!(maps(&e)[0].0, "$xrv64i2p1_m2p0_a2p1_f2p2_d2p2_c2p0_zicsr2p0_zifencei2p0_zmmul1p0_zaamo1p0_zalrsc1p0_zca1p0_zcd1p0");
    assert!(maps(&write(X86_64, &build(), "map_x86_64")).is_empty());
}

/// COMDAT：`.group` 在成员之前，内容是 GRP_COMDAT + 成员节与它的重定位节；成员带 SHF_GROUP，sh_info 指向签名符号
#[test]
fn comdat_group() {
    let mut o = Object::new();
    let t = o.add_section(".text", SectionKind::Text, 16);
    let at = o.append(t, &[0xC3], 16, 0x90);
    o.define("g", t, at, 1, Binding::Global, SymbolKind::Func);
    let s = o.add_section(".text.f", SectionKind::Text, 16);
    o.append(s, &[0xE8, 0, 0, 0, 0, 0xC3], 16, 0x90);
    o.define("f", s, 0, 6, Binding::Weak, SymbolKind::Func);
    let target = RelocTarget::Symbol(o.symbol("g"));
    o.add_reloc(s, reloc(0, 5, 1, X86Fixups::PLT32, target, 0));
    o.add_comdat("f", vec![s]);
    let mut out = Memory::new();
    ElfWriter::new(X86_64).write(&o, &mut out).unwrap();
    let bytes = out.into_bytes();
    if let Ok(dir) = std::env::var("MLIRTARGET_DUMP") {
        std::fs::write(format!("{dir}/comdat.o"), &bytes).unwrap();
    }
    let f = crate::ElfFile::parse("c.o", bytes).unwrap();
    let names: Vec<&str> = f.sections().iter().map(|s| s.name.as_str()).collect();
    let at = |n: &str| names.iter().position(|&x| x == n).unwrap();
    assert!(at(".group") < at(".text.f"));
    assert_eq!(f.groups(), [("f".to_string(), vec![at(".text.f"), at(".rela.text.f")])]);
    for n in [".text.f", ".rela.text.f"] {
        assert_ne!(f.sections()[at(n)].flags & 0x200, 0, "{n} 带 SHF_GROUP");
    }
    assert_eq!(f.sections()[at(".text")].flags & 0x200, 0);
}

/// `n` 个 `.text` 节各一个函数，最后一个里有一条到第一个的重定位；返回文件与读回的结果
fn many_sections(n: usize) -> (Vec<u8>, super::ElfFile) {
    let mut o = Object::new();
    for i in 0..n {
        let t = o.add_section(format!(".text.f{i}"), SectionKind::Text, 4);
        o.append(t, &[0xC0, 0x03, 0x5F, 0xD6], 4, 0);
        o.define(&format!("f{i}"), t, 0, 4, Binding::Global, SymbolKind::Func);
        if i + 1 == n {
            let first = o.symbol("f0");
            o.add_reloc(t, reloc(0, 4, 0, mlirformat::dialects::aarch64::Aarch64Fixups::CALL26, RelocTarget::Symbol(first), 0));
        }
    }
    let mut out = Memory::new();
    ElfWriter::new(Aarch64::new()).write(&o, &mut out).unwrap();
    let bytes = out.into_bytes();
    let f = super::ElfFile::parse("many.o", bytes.clone()).unwrap();
    (bytes, f)
}

/// 节数超过 16 位（j8executor 的一个 CGU 有 11.9 万节）：文件头写 0 / SHN_XINDEX，真值在 0 号节头；符号的节下标经
/// `.symtab_shndx`，下标恰好等于保留值（0xFFF1 是 SHN_ABS）的也不认错
#[test]
fn more_than_65280_sections() {
    let (d, f) = many_sections(66_000);
    assert_eq!((rd(&d, 0x3C, 2), rd(&d, 0x3E, 2)), (0, 0xFFFF));
    assert!(f.sections().len() > 66_000 && f.sections().iter().any(|s| s.name == ".symtab_shndx"));
    let mut seen = 0;
    for s in f.symbols().iter().filter(|s| s.name.starts_with('f')) {
        assert_eq!(f.sections()[s.shndx as usize].name, format!(".text.{}", s.name));
        seen += 1;
    }
    assert_eq!(seen, 66_000);
    let rel = f.sections().iter().position(|s| s.name == ".rela.text.f65999").unwrap();
    assert_eq!(f.symbols()[f.rel_table(rel).unwrap()[0].sym as usize].name, "f0");
}

/// 反例：放得下就照旧，文件头里是真实的节数，不多出 `.symtab_shndx`
#[test]
fn few_sections_keep_plain_header() {
    let (d, f) = many_sections(100);
    assert_eq!(rd(&d, 0x3C, 2) as usize, f.sections().len());
    assert_eq!(rd(&d, 0x3E, 2) as usize, f.sections().len() - 1);
    assert!(!f.sections().iter().any(|s| s.name == ".symtab_shndx"));
}
