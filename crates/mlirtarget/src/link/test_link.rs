//! 静态链接器：用小读取器读回可执行文件，核对入口、段、符号与重定位填写的值；
//! 设置 `MLIRTARGET_DUMP=<目录>` 时写出 `ours_start_<架构>`（以及设置 `MLIRTARGET_MUSL=<目录>` 时与 musl 链接的 `ours_musl_<架构>`），
//! 由 `scripts/link-check.sh` 在 qemu 里运行。

use mlirformat::FixupKind;
use mlirformat::dialects::x86::X86Fixups;
use std::collections::HashMap;

use super::{LinkArch, Linker};
use crate::elf::program;
use crate::{Aarch64, Binding, I386, Memory, Object, Reloc, RelocTarget, Riscv, SectionKind, SymbolKind, Target, X86_64};

/// 读回的可执行文件
struct Exe {
    bytes: Vec<u8>,
    entry: u64,
    /// （类型, 标志, 偏移, 地址, 文件大小, 内存大小）
    phdrs: Vec<(u32, u32, u64, u64, u64, u64)>,
    symbols: HashMap<String, u64>,
}

fn rd(d: &[u8], at: usize, n: usize) -> u64 {
    d[at..at + n].iter().rev().fold(0, |v, &x| v << 8 | u64::from(x))
}

fn read(bytes: Vec<u8>) -> Exe {
    let d = &bytes;
    assert_eq!(&d[..4], b"\x7FELF");
    let c64 = d[4] == 2;
    let w = if c64 { 8 } else { 4 };
    assert_eq!(rd(d, 16, 2), 2, "ET_EXEC");
    let entry = rd(d, 24, w);
    let (phoff, shoff) = (rd(d, 24 + w, w) as usize, rd(d, 24 + 2 * w, w) as usize);
    let at = 24 + 3 * w + 4;
    let (phent, phnum, shent, shnum) = (rd(d, at + 2, 2) as usize, rd(d, at + 4, 2) as usize, rd(d, at + 6, 2) as usize, rd(d, at + 8, 2) as usize);
    let phdrs = (0..phnum)
        .map(|i| {
            let b = phoff + i * phent;
            if c64 {
                (rd(d, b, 4) as u32, rd(d, b + 4, 4) as u32, rd(d, b + 8, 8), rd(d, b + 16, 8), rd(d, b + 32, 8), rd(d, b + 40, 8))
            } else {
                (rd(d, b, 4) as u32, rd(d, b + 24, 4) as u32, rd(d, b + 4, 4), rd(d, b + 8, 4), rd(d, b + 16, 4), rd(d, b + 20, 4))
            }
        })
        .collect();
    // （类型, 偏移, 大小, link）
    let sh: Vec<(u32, usize, usize, usize)> = (0..shnum)
        .map(|i| {
            let b = shoff + i * shent;
            (rd(d, b + 4, 4) as u32, rd(d, b + 8 + 2 * w, w) as usize, rd(d, b + 8 + 3 * w, w) as usize, rd(d, b + 8 + 4 * w, 4) as usize)
        })
        .collect();
    let mut symbols = HashMap::new();
    if let Some(st) = sh.iter().find(|s| s.0 == 2) {
        let strtab = sh[st.3].1;
        let ent = if c64 { 24 } else { 16 };
        for i in 1..st.2 / ent {
            let b = st.1 + i * ent;
            let name_at = strtab + rd(d, b, 4) as usize;
            let end = d[name_at..].iter().position(|&c| c == 0).unwrap() + name_at;
            let value = if c64 { rd(d, b + 8, 8) } else { rd(d, b + 4, 4) };
            symbols.insert(String::from_utf8(d[name_at..end].to_vec()).unwrap(), value);
        }
    }
    Exe { bytes, entry, phdrs, symbols }
}

impl Exe {
    /// 虚拟地址 `addr` 处的 `n` 个字节（经 `PT_LOAD` 映射到文件）
    fn at(&self, addr: u64, n: usize) -> &[u8] {
        let p = self.phdrs.iter().find(|p| p.0 == 1 && (p.3..p.3 + p.4).contains(&addr)).expect("地址在某个段的文件部分里");
        let off = (p.2 + addr - p.3) as usize;
        &self.bytes[off..off + n]
    }

    fn u32_at(&self, addr: u64) -> u32 {
        rd(self.at(addr, 4), 0, 4) as u32
    }

    fn sym(&self, n: &str) -> u64 {
        *self.symbols.get(n).unwrap_or_else(|| panic!("没有符号 {n}"))
    }
}

fn link(l: &Linker) -> Result<Exe, crate::TargetError> {
    let mut out = Memory::new();
    l.emit(&mut out, &crate::test_exec())?;
    Ok(read(out.into_bytes()))
}

fn dump(name: &str, l: &Linker) {
    if let Ok(dir) = std::env::var("MLIRTARGET_DUMP") {
        let mut out = Memory::new();
        l.emit(&mut out, &crate::test_exec()).unwrap();
        std::fs::write(format!("{dir}/{name}"), out.into_bytes()).unwrap();
    }
}

/// 段：可读文件头段、可执行段、可写段，虚拟地址与文件偏移按页同余；`PT_GNU_STACK` 不可执行
fn check_segments(e: &Exe, page: u64) {
    let loads: Vec<_> = e.phdrs.iter().filter(|p| p.0 == 1).collect();
    assert_eq!(loads.iter().map(|p| p.1).collect::<Vec<_>>(), [4, 5, 6]);
    assert!(loads.iter().all(|p| p.3 % page == p.2 % page));
    assert_eq!(loads[0].2, 0, "文件头在第一个段里");
    assert!(e.phdrs.iter().any(|p| p.0 == 0x6474_E551 && p.1 == 6));
}

/// 四个架构的裸 `_start` 程序：入口、段，以及代码里对 `ptr` / `code` 的引用与数据里指向 `msg` 的指针
#[test]
fn start_programs() {
    // aarch64：adrp/ldr 引用 ptr，ptr 里是 msg 的地址
    let mut l = Linker::new(Aarch64::new());
    l.add_object("start.o", &program("aarch64", false)).unwrap();
    let e = link(&l).unwrap();
    check_segments(&e, 0x1_0000);
    assert_eq!(e.entry, e.sym("_start"));
    let ptr = e.sym("ptr");
    assert_eq!(rd(e.at(ptr, 8), 0, 8), e.sym("msg"));
    let adrp = e.u32_at(e.entry + 4);
    let imm = (i64::from(adrp >> 5 & 0x7_FFFF) << 2 | i64::from(adrp >> 29 & 3)) << 12;
    assert_eq!((e.entry + 4) as i64 & !0xFFF, (ptr as i64 & !0xFFF) - imm);
    assert_eq!(u64::from(e.u32_at(e.entry + 8) >> 10 & 0xFFF) << 3, ptr & 0xFFF);
    dump("ours_start_aarch64", &l);

    // x86-64：mov rsi, [rip + ptr]
    let mut l = Linker::new(X86_64);
    l.add_object("start.o", &program("x86_64", false)).unwrap();
    let e = link(&l).unwrap();
    check_segments(&e, 0x1000);
    let disp = e.u32_at(e.entry + 13) as i32 as i64;
    assert_eq!(e.entry as i64 + 17 + disp, e.sym("ptr") as i64);
    assert_eq!(rd(e.at(e.sym("ptr"), 8), 0, 8), e.sym("msg"));
    dump("ours_start_x86_64", &l);

    // i386：mov ecx, [ptr]（REL：addend 在节内容里，这里是 0）
    let mut l = Linker::new(I386);
    l.add_object("start.o", &program("i386", false)).unwrap();
    let e = link(&l).unwrap();
    assert_eq!(u64::from(e.u32_at(e.entry + 12)), e.sym("ptr"));
    assert_eq!(u64::from(e.u32_at(e.sym("ptr"))), e.sym("msg"));
    dump("ours_start_i386", &l);

    // riscv64：auipc + ld 引用 ptr（pcrel_lo 取配对 auipc 的值）
    let mut l = Linker::new(Riscv::rv64(0));
    l.add_object("start.o", &program("riscv64", false)).unwrap();
    let e = link(&l).unwrap();
    let auipc = i64::from(e.u32_at(e.entry + 4) as i32 >> 12) << 12;
    let lo = i64::from(e.u32_at(e.entry + 8) as i32 >> 20);
    assert_eq!(e.entry as i64 + 4 + auipc + lo, e.sym("ptr") as i64);
    dump("ours_start_riscv64", &l);
}

/// 链接脚本：地址、对齐、符号赋值、`PROVIDE`（没人引用的不定义）、`/DISCARD/`、`ENTRY`、孤儿节（`.rodata`）插位
#[test]
fn script_layout() {
    let script = "
        ENTRY(_start)
        SECTIONS {
          . = 0x80000000;
          .text : { *(.text.start) *(.text*) }
          . = ALIGN(0x1000);
          .data : { *(.data*) *(.sdata*) LONG(0x12345678) }
          .bss (NOLOAD) : { *(.bss*) *(COMMON) }
          /DISCARD/ : { *(.comment) }
          . = ALIGN(16);
          . = . + 0x1000;
          __stack_top = .;
          PROVIDE(unused_sym = 1);
        }";
    let mut l = Linker::new(Riscv::rv64(0));
    l.add_object("start.o", &program("riscv64", false)).unwrap();
    l.script(script).unwrap();
    let e = link(&l).unwrap();
    assert_eq!(e.entry, e.sym("_start"));
    assert!((0x8000_0000..0x8000_0100).contains(&e.entry), ".text 从脚本给的地址起，入口取 ENTRY");
    let auipc = i64::from(e.u32_at(e.entry + 4) as i32 >> 12) << 12;
    let lo = i64::from(e.u32_at(e.entry + 8) as i32 >> 20);
    assert_eq!(e.entry as i64 + 4 + auipc + lo, e.sym("ptr") as i64);
    let ptr = e.sym("ptr");
    let data = e.phdrs.iter().find(|p| p.0 == 1 && p.1 & 2 != 0).unwrap().3;
    assert_eq!(data % 0x1000, 0, ".data 在 ALIGN(0x1000) 之后");
    assert!((data..data + 0x100).contains(&ptr));
    assert_eq!(rd(e.at(ptr, 8), 0, 8), e.sym("msg"));
    // 同 lld 的 findOrphanPos：.rodata 与 .text 最相近、rank 比它小，插在它前面（`. = 地址` 之后）
    assert!(e.sym("msg") == 0x8000_0000 && e.sym("msg") < e.entry, "孤儿 .rodata 插在 .text 前");
    let top = e.sym("__stack_top");
    assert_eq!(top % 16, 0);
    assert!(top >= ptr + 0x1000);
    assert!(!e.symbols.contains_key("unused_sym"), "没人引用的 PROVIDE 不定义");
    let loads: Vec<_> = e.phdrs.iter().filter(|p| p.0 == 1).collect();
    assert!(loads.iter().all(|p| p.3 % 0x1000 == p.2 % 0x1000));
    assert_eq!(loads[0].3, 0x8000_0000, "文件头不进段");
    // LONG 数据项紧跟 .data 的输入节
    let data_end = loads.iter().find(|p| p.1 & 2 != 0).map(|p| p.3 + p.4).unwrap();
    assert_eq!(e.u32_at(data_end - 4), 0x1234_5678);
}

/// 与 musl 静态链接（需要 `MLIRTARGET_MUSL=<目录>`，目录下是 `<aarch64|x86_64|x86|riscv64>/usr/lib/{crt1.o,crti.o,crtn.o,libc.a}`）
#[test]
fn musl_programs() {
    let Ok(dir) = std::env::var("MLIRTARGET_MUSL") else {
        eprintln!("没有 MLIRTARGET_MUSL，跳过");
        return;
    };
    let new = |arch: &str| match arch {
        "aarch64" => Linker::new(Aarch64::new()),
        "x86_64" => Linker::new(X86_64),
        "i386" => Linker::new(I386),
        _ => Linker::new(Riscv::rv64gc()),
    };
    for (arch, d) in [("aarch64", "aarch64"), ("x86_64", "x86_64"), ("i386", "x86"), ("riscv64", "riscv64")] {
        let lib = format!("{dir}/{d}/usr/lib");
        let file = |n: &str| std::fs::read(format!("{lib}/{n}")).unwrap();
        let mut l = new(arch);
        l.add_elf("crt1.o", file("crt1.o")).unwrap();
        l.add_elf("crti.o", file("crti.o")).unwrap();
        l.add_object("main.o", &program(arch, true)).unwrap();
        l.add_archive("libc.a", &file("libc.a")).unwrap();
        l.add_elf("crtn.o", file("crtn.o")).unwrap();
        let e = link(&l).unwrap_or_else(|err| panic!("{arch}：{err}"));
        assert_eq!(e.entry, e.sym("_start"), "{arch}");
        assert!(e.symbols.contains_key("puts") && e.symbols.contains_key("__libc_start_main"), "{arch}");
        assert!(!e.symbols.contains_key("printf"), "{arch}：没用到的成员不该拉进来");
        dump(&format!("ours_musl_{arch}"), &l);
    }
}

// ---- 符号解析的小例子（x86-64，手搭目标文件） ----

/// 一个目标文件：定义 `defs`（名字, 绑定, 字节），每个定义里 `calls` 列出的符号用 `call rel32` 调用
fn obj(defs: &[(&str, Binding, &[&str])]) -> Object {
    let mut o = Object::new();
    let t = o.add_section(".text", SectionKind::Text, 16);
    for (name, binding, calls) in defs {
        let mut code = Vec::new();
        for _ in *calls {
            code.extend_from_slice(&[0xE8, 0, 0, 0, 0]);
        }
        code.push(0xC3);
        let at = o.append(t, &code, 16, 0x90);
        o.define(name, t, at, code.len() as u64, *binding, SymbolKind::Func);
        for (k, c) in calls.iter().enumerate() {
            let target = RelocTarget::Symbol(o.symbol(c));
            o.add_reloc(t, Reloc { insn: at + 5 * k as u64, len: 5, at: 1, fixup: X86Fixups::PLT32, target, addend: 0 });
        }
    }
    o
}

fn elf(o: &Object) -> Vec<u8> {
    let mut out = Memory::new();
    crate::ElfWriter::new(X86_64).write(o, &mut out).unwrap();
    out.into_bytes()
}

/// GNU ar：成员名超过 15 个字符的放进 `//` 长名字表
fn ar(members: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut long = Vec::new();
    let mut names = Vec::new();
    for (n, _) in members {
        if n.len() > 15 {
            names.push(format!("/{}", long.len()));
            long.extend_from_slice(format!("{n}/\n").as_bytes());
        } else {
            names.push(format!("{n}/"));
        }
    }
    let mut out = b"!<arch>\n".to_vec();
    let member = |out: &mut Vec<u8>, name: &str, body: &[u8]| {
        out.extend_from_slice(format!("{name:<16}{:<12}{:<6}{:<6}{:<8}{:<10}`\n", 0, 0, 0, 644, body.len()).as_bytes());
        out.extend_from_slice(body);
        if body.len() % 2 == 1 {
            out.push(b'\n');
        }
    };
    if !long.is_empty() {
        member(&mut out, "//", &long);
    }
    for ((_, body), name) in members.iter().zip(&names) {
        member(&mut out, name, body);
    }
    out
}

#[test]
fn archive_pulls_only_needed_members() {
    let lib = ar(&[
        ("helper.o", elf(&obj(&[("helper", Binding::Global, &["deep"])]))),
        ("a_very_long_member_name.o", elf(&obj(&[("deep", Binding::Global, &[])]))),
        ("unused.o", elf(&obj(&[("unused", Binding::Global, &["nowhere"])]))),
    ]);
    let mut l = Linker::new(X86_64);
    l.add_object("main.o", &obj(&[("_start", Binding::Global, &["helper"])])).unwrap();
    l.add_archive("lib.a", &lib).unwrap();
    let e = link(&l).unwrap();
    assert!(!e.symbols.contains_key("unused"));
    // call helper：rel32 = helper − (call 末尾)
    let rel = e.u32_at(e.entry + 1) as i32 as i64;
    assert_eq!(e.entry as i64 + 5 + rel, e.sym("helper") as i64);
    let rel = e.u32_at(e.sym("helper") + 1) as i32 as i64;
    assert_eq!(e.sym("helper") as i64 + 5 + rel, e.sym("deep") as i64);
}

#[test]
fn resolution_errors_and_weak() {
    // 两个强定义
    let mut l = Linker::new(X86_64);
    l.add_object("a.o", &obj(&[("_start", Binding::Global, &[]), ("f", Binding::Global, &[])])).unwrap();
    l.add_object("b.o", &obj(&[("f", Binding::Global, &[])])).unwrap();
    assert!(link(&l).err().unwrap().message().contains("重复定义"));
    // 未定义
    let mut l = Linker::new(X86_64);
    l.add_object("a.o", &obj(&[("_start", Binding::Global, &["missing"])])).unwrap();
    assert!(link(&l).err().unwrap().message().contains("missing"));
    // 弱定义被强定义覆盖
    let mut l = Linker::new(X86_64);
    l.add_object("a.o", &obj(&[("_start", Binding::Global, &["f"]), ("f", Binding::Weak, &[])])).unwrap();
    l.add_object("b.o", &obj(&[("f", Binding::Global, &[]), ("g", Binding::Global, &[])])).unwrap();
    let e = link(&l).unwrap();
    let rel = e.u32_at(e.entry + 1) as i32 as i64;
    assert_eq!(e.entry as i64 + 5 + rel, e.sym("f") as i64);
    assert_eq!(e.sym("g") - e.sym("f"), 16, "f 取 b.o 里的强定义");
    // 没有入口
    let mut l = Linker::new(X86_64);
    l.add_object("a.o", &obj(&[("main", Binding::Global, &[])])).unwrap();
    assert!(link(&l).is_err());
}

/// GOT：`mov rax, [rip + f@GOTPCREL]` 指向的槽里是 f 的地址
#[test]
fn got_slots() {
    let mut o = obj(&[("_start", Binding::Global, &[]), ("f", Binding::Global, &[])]);
    let t = o.section(".text").unwrap();
    let at = o.append(t, &[0x48, 0x8B, 0x05, 0, 0, 0, 0], 16, 0x90);
    o.define("g", t, at, 7, Binding::Global, SymbolKind::Func);
    let f = RelocTarget::Symbol(o.symbol("f"));
    o.add_reloc(t, Reloc { insn: at, len: 7, at: 3, fixup: X86Fixups::REX_GOTPCRELX, target: f, addend: 0 });
    let bytes = elf(&o);
    let mut l = Linker::new(X86_64);
    l.add_elf("a.o", bytes.clone()).unwrap();
    l.relax(false);
    let e = link(&l).unwrap();
    let g = e.sym("g");
    let slot = (g as i64 + 7 + i64::from(e.u32_at(g + 3) as i32)) as u64;
    assert_eq!(rd(e.at(slot, 8), 0, 8), e.sym("f"));
    assert!(X86_64.uses_got(42));
    // 开松弛（缺省）：同 lld 改成 `lea rax, [rip + f]`
    let mut l = Linker::new(X86_64);
    l.add_elf("a.o", bytes).unwrap();
    let e = link(&l).unwrap();
    let g = e.sym("g");
    assert_eq!(e.at(g, 3), [0x48, 0x8D, 0x05]);
    assert_eq!((g as i64 + 7 + i64::from(e.u32_at(g + 3) as i32)) as u64, e.sym("f"));
}

/// 一个目标文件：`_start`（若 `start`）调用 `f`；`f` 单独放在 `.text.f`，以 `f` 为签名的 COMDAT 节组，函数体是 `ret` 前 `body` 个 `nop`
fn comdat_obj(start: bool, body: usize) -> Object {
    let mut o = Object::new();
    if start {
        let t = o.add_section(".text", SectionKind::Text, 16);
        let at = o.append(t, &[0xE8, 0, 0, 0, 0, 0xC3], 16, 0x90);
        o.define("_start", t, at, 6, Binding::Global, SymbolKind::Func);
        let target = RelocTarget::Symbol(o.symbol("f"));
        o.add_reloc(t, Reloc { insn: at, len: 5, at: 1, fixup: X86Fixups::PLT32, target, addend: 0 });
    }
    let s = o.add_section(".text.f", SectionKind::Text, 16);
    let mut code = vec![0x90; body];
    code.push(0xC3);
    let at = o.append(s, &code, 16, 0x90);
    o.define("f", s, at, code.len() as u64, Binding::Weak, SymbolKind::Func);
    o.add_comdat("f", vec![s]);
    o
}

#[test]
fn comdat_keeps_first() {
    // 同签名的节组只留先载入的一个：f 取 a.o 里 1 字节的那份，b.o 的 .text.f 整节丢弃
    let mut l = Linker::new(X86_64);
    l.add_object("a.o", &comdat_obj(true, 0)).unwrap();
    l.add_object("b.o", &comdat_obj(false, 7)).unwrap();
    let e = link(&l).unwrap();
    let f = e.sym("f");
    let rel = e.u32_at(e.entry + 1) as i32 as i64;
    assert_eq!(e.entry as i64 + 5 + rel, f as i64);
    assert_eq!(e.u32_at(f) & 0xFF, 0xC3, "f 是 a.o 的那份（第一字节就是 ret）");
}

// ---- 可合并的常量节（x86-64，手搭目标文件，写出后把节头改成 SHF_MERGE） ----

/// ELF64 目标文件 `bytes` 里名为 `name` 的节标成可合并（`SHF_MERGE`）、条目 `entsize` 字节
fn set_merge(bytes: &mut [u8], name: &str, entsize: u64) {
    let shoff = rd(bytes, 0x28, 8) as usize;
    let (shentsize, shnum, shstrndx) = (rd(bytes, 0x3A, 2) as usize, rd(bytes, 0x3C, 2) as usize, rd(bytes, 0x3E, 2) as usize);
    let strtab = rd(bytes, shoff + shstrndx * shentsize + 0x18, 8) as usize;
    for i in 0..shnum {
        let h = shoff + i * shentsize;
        let n = strtab + rd(bytes, h, 4) as usize;
        let end = bytes[n..].iter().position(|&b| b == 0).unwrap();
        if &bytes[n..n + end] == name.as_bytes() {
            let flags = rd(bytes, h + 8, 8) | 0x10;
            bytes[h + 8..h + 16].copy_from_slice(&flags.to_le_bytes());
            bytes[h + 56..h + 64].copy_from_slice(&entsize.to_le_bytes());
            return;
        }
    }
    panic!("没有节 {name}");
}

/// 一个目标文件：`.rodata.cst8` 里两个常量（符号 `<p>0`、`<p>1`）；`start` 时另有 `_start` 与 `.data` 里的
/// `ptrs`（依次指向 `other`、本文件常量节里偏移 8 处的局部标签）
fn cst_obj(p: &str, consts: [u64; 2], start: Option<&str>) -> Vec<u8> {
    let mut o = Object::new();
    let c = o.add_section(".rodata.cst8", SectionKind::ReadOnly, 8);
    for (k, v) in consts.iter().enumerate() {
        let at = o.append(c, &v.to_le_bytes(), 8, 0);
        o.define(&format!("{p}{k}"), c, at, 8, Binding::Global, SymbolKind::Object);
    }
    if let Some(other) = start {
        let t = o.add_section(".text", SectionKind::Text, 16);
        let at = o.append(t, &[0xC3], 16, 0x90);
        o.define("_start", t, at, 1, Binding::Global, SymbolKind::Func);
        let d = o.add_section(".data", SectionKind::Data, 8);
        let at = o.append(d, &[0; 16], 8, 0);
        o.define("ptrs", d, at, 16, Binding::Global, SymbolKind::Object);
        let target = RelocTarget::Symbol(o.symbol(other));
        o.add_reloc(d, Reloc { insn: at, len: 8, at: 0, fixup: FixupKind::ABS64, target, addend: 0 });
        o.add_reloc(d, Reloc { insn: at + 8, len: 8, at: 0, fixup: FixupKind::ABS64, target: RelocTarget::Here(c, 8), addend: 0 });
    }
    let mut b = elf(&o);
    set_merge(&mut b, ".rodata.cst8", 8);
    b
}

#[test]
fn merge_constants() {
    let mut l = Linker::new(X86_64);
    l.add_elf("a.o", cst_obj("a", [1, 2], Some("b0"))).unwrap();
    l.add_elf("b.o", cst_obj("b", [2, 3], None)).unwrap();
    let e = link(&l).unwrap();
    // 相同的常量 2 只放一份：b0 与 a1 同址，三个常量挨着
    assert_eq!(e.sym("a1"), e.sym("b0"));
    assert_eq!(e.sym("a0") + 8, e.sym("a1"));
    assert_eq!(e.sym("b1"), e.sym("a1") + 8);
    assert_eq!(rd(e.at(e.sym("b1"), 8), 0, 8), 3);
    // 指向合并节的重定位（符号、节里的局部标签）按条目换算
    let ptrs = e.sym("ptrs");
    assert_eq!(rd(e.at(ptrs, 8), 0, 8), e.sym("b0"));
    assert_eq!(rd(e.at(ptrs + 8, 8), 0, 8), e.sym("a1"));
}
