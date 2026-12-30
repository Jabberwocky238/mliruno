//! 链接验证用的小程序：各架构一个 `_start`，从 `.data` 里的指针（数据重定位 `abs64` / `abs32`）取到 `.rodata` 的 "hi\n"，
//! 写到标准输出，再以 `.data` 里的 42 为退出码退出。aarch64 走方言汇编 → [`ObjectBuilder`]，其余用 llvm-mc 的编码手搭。
//!
//! 另一组是 C 的 `main`：调 libc 的 `puts` 打印 "hi"，返回 42；与 musl 的 `crt1.o crti.o libc.a crtn.o` 静态链接（验证对外部函数的调用重定位）。
//!
//! 设置 `MLIRTARGET_DUMP=<目录>` 时写出 `link_<架构>.o` 与 `main_<架构>.o`，供 `ld.lld -static -e _start` 链接后在 qemu 里运行
//! （步骤见 SPEC 8.2 的验证说明）。这里只检查能写出。


use mlirformat::dialects::riscv::RiscvFixups;
use mlirformat::FixupKind;
use mlirformat::dialects::x86::X86Fixups;
use mlircontext::{At, Context, StaticSingleAssignment};
use mlirformat::dialects::memref::{GlobalOp, MemrefDialect};

use super::{Aarch64, ElfArch, ElfWriter, I386, Riscv, X86_64};
use crate::{Binding, Memory, Module, Object, ObjectBuilder, Reloc, RelocTarget, SectionKind, SymbolKind};

/// 数据：`msg`（只读 "hi\n"）、`code`（可写 i32 42）
const DATA: &str = r#"memref.global constant @msg : memref<3xi8> = dense<[104, 105, 10]>
memref.global @code : memref<1xi32> = dense<42>
"#;

/// `main` 用的数据：`msg` 是 C 字符串 "hi"
const MAIN_DATA: &str = r#"memref.global constant @msg : memref<3xi8> = dense<[104, 105, 0]>
memref.global @code : memref<1xi32> = dense<42>
"#;

fn dialects() -> mlirformat::Dialects {
    use mlirformat::Dialect;
    use mlirformat::dialects::aarch64::Aarch64 as Isa;
    use mlirformat::dialects::func::{FuncDialect, FuncOp};
    let mut ds = mlirformat::Dialects::new();
    ds.add(Isa::default());
    let mut f = FuncDialect::default();
    f.register_op::<FuncOp>();
    ds.add(f);
    let mut m = MemrefDialect::default();
    m.register_op::<GlobalOp>();
    ds.add(m);
    ds
}

/// 数据节里再加一个指向 `msg` 的指针 `ptr`（数据重定位）
fn add_ptr(o: &mut Object, ptr_bytes: u8) {
    let d = o.section(".data").unwrap();
    let at = o.append(d, &vec![0; ptr_bytes as usize], u64::from(ptr_bytes), 0);
    o.define("ptr", d, at, u64::from(ptr_bytes), Binding::Global, SymbolKind::Object);
    let msg = o.symbol("msg");
    let fixup = if ptr_bytes == 8 { FixupKind::ABS64 } else { FixupKind::ABS32 };
    o.add_reloc(d, Reloc { insn: at, len: u32::from(ptr_bytes), at: 0, fixup, target: RelocTarget::Symbol(msg), addend: 0 });
}

/// 只有数据的目标文件（再由调用方补代码）
fn data_only(layout: &crate::Layout, src: &str) -> Object {
    let ds = dialects();
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
    let ssa = StaticSingleAssignment::new(&mut cfg);
    ObjectBuilder::new().build(&crate::test_exec(), Module { dialects: &ds, ctx: &ctx, ssa: &ssa, body: ssa.cfg().top() }, layout).unwrap()
}

fn emit(arch: impl ElfArch + 'static, o: &Object, name: &str) -> Vec<u8> {
    let mut out = Memory::new();
    ElfWriter::new(arch).write(o, &mut out).unwrap();
    let bytes = out.into_bytes();
    if let Ok(dir) = std::env::var("MLIRTARGET_DUMP") {
        std::fs::write(format!("{dir}/link_{name}.o"), &bytes).unwrap();
    }
    bytes
}

fn start(o: &mut Object, code: &[u8], align: u64, fill: u8) -> crate::SectionId {
    func(o, "_start", code, align, fill)
}

fn func(o: &mut Object, name: &str, code: &[u8], align: u64, fill: u8) -> crate::SectionId {
    let t = o.section(".text").unwrap();
    let at = o.append(t, code, align, fill);
    o.define(name, t, at, code.len() as u64, Binding::Global, SymbolKind::Func);
    t
}

fn sym(o: &mut Object, name: &str) -> RelocTarget {
    RelocTarget::Symbol(o.symbol(name))
}

/// aarch64：数据 `data` 加一个函数 `name`（方言汇编 `src`）
fn aarch64_object(data: &str, name: &str, src: &str) -> Object {
    use mlirformat::dialects::func::FuncOp;
    let ds = dialects();
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), data).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let top = ssa.cfg().top();
    let f = FuncOp { sym_name: name.into(), ..FuncOp::default() };
    let op = ds.create_op(&mut ssa, &f, At::End(top));
    let r = ssa.op(op).regions()[0];
    ds.parse_asm("aarch64", &ctx, &mut ssa, r, src).unwrap();
    ObjectBuilder::new().build(&crate::test_exec(), Module { dialects: &ds, ctx: &ctx, ssa: &ssa, body: top }, &Aarch64::new().layout()).unwrap()
}

fn build_aarch64_main() -> Object {
    let src = "stp x29, x30, [sp, #-16]!\nadrp x0, msg\nadd x0, x0, :lo12:msg\nbl puts\n\
               adrp x8, code\nldr w0, [x8, :lo12:code]\nldp x29, x30, [sp], #16\nret\n";
    aarch64_object(MAIN_DATA, "main", src)
}

fn build_x86_64_main() -> Object {
    let arch = X86_64;
    let mut o = data_only(&arch.layout(), MAIN_DATA);
    #[rustfmt::skip]
    let code = [
        0x53,                         // push rbx（对齐栈）
        0x48, 0x8D, 0x3D, 0, 0, 0, 0, // lea rdi, [rip + msg]
        0xE8, 0, 0, 0, 0,             // call puts
        0x8B, 0x05, 0, 0, 0, 0,       // mov eax, [rip + code]
        0x5B,                         // pop rbx
        0xC3,                         // ret
    ];
    let t = func(&mut o, "main", &code, 16, 0x90);
    let (m, p, c) = (sym(&mut o, "msg"), sym(&mut o, "puts"), sym(&mut o, "code"));
    o.add_reloc(t, Reloc { insn: 1, len: 7, at: 3, fixup: X86Fixups::REL32, target: m, addend: 0 });
    o.add_reloc(t, Reloc { insn: 8, len: 5, at: 1, fixup: X86Fixups::PLT32, target: p, addend: 0 });
    o.add_reloc(t, Reloc { insn: 13, len: 6, at: 2, fixup: X86Fixups::REL32, target: c, addend: 0 });
    o
}

fn build_i386_main() -> Object {
    let arch = I386;
    let mut o = data_only(&arch.layout(), MAIN_DATA);
    #[rustfmt::skip]
    let code = [
        0x83, 0xEC, 0x0C,   // sub esp, 12
        0x68, 0, 0, 0, 0,   // push msg
        0xE8, 0, 0, 0, 0,   // call puts
        0x83, 0xC4, 0x10,   // add esp, 16
        0xA1, 0, 0, 0, 0,   // mov eax, [code]
        0xC3,               // ret
    ];
    let t = func(&mut o, "main", &code, 16, 0x90);
    let (m, p, c) = (sym(&mut o, "msg"), sym(&mut o, "puts"), sym(&mut o, "code"));
    o.add_reloc(t, Reloc { insn: 3, len: 5, at: 1, fixup: FixupKind::ABS32, target: m, addend: 0 });
    o.add_reloc(t, Reloc { insn: 8, len: 5, at: 1, fixup: X86Fixups::PLT32, target: p, addend: 0 });
    o.add_reloc(t, Reloc { insn: 16, len: 5, at: 1, fixup: FixupKind::ABS32, target: c, addend: 0 });
    o
}

fn build_riscv64_main() -> Object {
    let arch = Riscv::rv64(Riscv::FLOAT_ABI_DOUBLE);
    let mut o = data_only(&arch.layout(), MAIN_DATA);
    #[rustfmt::skip]
    let code = [
        0x13, 0x01, 0x01, 0xFF, // addi sp, sp, -16
        0x23, 0x34, 0x11, 0x00, // sd ra, 8(sp)
        0x17, 0x05, 0x00, 0x00, // auipc a0, %pcrel_hi(msg)
        0x13, 0x05, 0x05, 0x00, // addi a0, a0, %pcrel_lo(.L0)
        0x97, 0x00, 0x00, 0x00, 0xE7, 0x80, 0x00, 0x00, // call puts
        0x97, 0x02, 0x00, 0x00, // auipc t0, %pcrel_hi(code)
        0x03, 0xA5, 0x02, 0x00, // lw a0, %pcrel_lo(.L1)(t0)
        0x83, 0x30, 0x81, 0x00, // ld ra, 8(sp)
        0x13, 0x01, 0x01, 0x01, // addi sp, sp, 16
        0x67, 0x80, 0x00, 0x00, // ret
    ];
    let t = func(&mut o, "main", &code, 4, 0);
    let (m, p, c) = (sym(&mut o, "msg"), sym(&mut o, "puts"), sym(&mut o, "code"));
    let r = |insn, len, fixup, target| Reloc { insn, len, at: 0, fixup, target, addend: 0 };
    o.add_reloc(t, r(8, 4, RiscvFixups::PCREL_HI20, m));
    o.add_reloc(t, r(12, 4, RiscvFixups::PCREL_LO12_I, RelocTarget::Here(t, 8)));
    o.add_reloc(t, r(16, 8, RiscvFixups::CALL, p));
    o.add_reloc(t, r(24, 4, RiscvFixups::PCREL_HI20, c));
    o.add_reloc(t, r(28, 4, RiscvFixups::PCREL_LO12_I, RelocTarget::Here(t, 24)));
    o
}

fn build_aarch64_program() -> Object {
    let src = "movz x0, #1\nadrp x1, ptr\nldr x1, [x1, :lo12:ptr]\nmovz x2, #3\nmovz x8, #64\nsvc #0\n\
               adrp x3, code\nadd x3, x3, :lo12:code\nldr w0, [x3]\nmovz x8, #93\nsvc #0\n";
    let mut o = aarch64_object(DATA, "_start", src);
    add_ptr(&mut o, 8);
    o
}

fn build_x86_64_program() -> Object {
    let arch = X86_64;
    let mut o = data_only(&arch.layout(), DATA);
    add_ptr(&mut o, 8);
    #[rustfmt::skip]
    let code = [
        0xB8, 1, 0, 0, 0,             // mov eax, 1
        0xBF, 1, 0, 0, 0,             // mov edi, 1
        0x48, 0x8B, 0x35, 0, 0, 0, 0, // mov rsi, [rip + ptr]
        0xBA, 3, 0, 0, 0,             // mov edx, 3
        0x0F, 0x05,                   // syscall
        0x8B, 0x3D, 0, 0, 0, 0,       // mov edi, [rip + code]
        0xB8, 60, 0, 0, 0,            // mov eax, 60
        0x0F, 0x05,                   // syscall
    ];
    let t = start(&mut o, &code, 16, 0x90);
    let (p, c) = (sym(&mut o, "ptr"), sym(&mut o, "code"));
    o.add_reloc(t, Reloc { insn: 10, len: 7, at: 3, fixup: X86Fixups::REL32, target: p, addend: 0 });
    o.add_reloc(t, Reloc { insn: 24, len: 6, at: 2, fixup: X86Fixups::REL32, target: c, addend: 0 });
    o
}

fn build_i386_program() -> Object {
    let arch = I386;
    let mut o = data_only(&arch.layout(), DATA);
    add_ptr(&mut o, 4);
    #[rustfmt::skip]
    let code = [
        0xB8, 4, 0, 0, 0,       // mov eax, 4
        0xBB, 1, 0, 0, 0,       // mov ebx, 1
        0x8B, 0x0D, 0, 0, 0, 0, // mov ecx, [ptr]
        0xBA, 3, 0, 0, 0,       // mov edx, 3
        0xCD, 0x80,             // int 0x80
        0x8B, 0x1D, 0, 0, 0, 0, // mov ebx, [code]
        0xB8, 1, 0, 0, 0,       // mov eax, 1
        0xCD, 0x80,             // int 0x80
    ];
    let t = start(&mut o, &code, 16, 0x90);
    let (p, c) = (sym(&mut o, "ptr"), sym(&mut o, "code"));
    o.add_reloc(t, Reloc { insn: 10, len: 6, at: 2, fixup: FixupKind::ABS32, target: p, addend: 0 });
    o.add_reloc(t, Reloc { insn: 23, len: 6, at: 2, fixup: FixupKind::ABS32, target: c, addend: 0 });
    o
}

fn build_riscv64_program() -> Object {
    let arch = Riscv::rv64(0);
    let mut o = data_only(&arch.layout(), DATA);
    add_ptr(&mut o, 8);
    #[rustfmt::skip]
    let code = [
        0x13, 0x05, 0x10, 0x00, // li a0, 1
        0x97, 0x05, 0x00, 0x00, // auipc a1, %pcrel_hi(ptr)
        0x83, 0xB5, 0x05, 0x00, // ld a1, %pcrel_lo(.L0)(a1)
        0x13, 0x06, 0x30, 0x00, // li a2, 3
        0x93, 0x08, 0x00, 0x04, // li a7, 64
        0x73, 0x00, 0x00, 0x00, // ecall
        0x97, 0x02, 0x00, 0x00, // auipc t0, %pcrel_hi(code)
        0x03, 0xA5, 0x02, 0x00, // lw a0, %pcrel_lo(.L1)(t0)
        0x93, 0x08, 0xD0, 0x05, // li a7, 93
        0x73, 0x00, 0x00, 0x00, // ecall
    ];
    let t = start(&mut o, &code, 4, 0);
    let (p, c) = (sym(&mut o, "ptr"), sym(&mut o, "code"));
    let r = |insn, fixup, target| Reloc { insn, len: 4, at: 0, fixup, target, addend: 0 };
    o.add_reloc(t, r(4, RiscvFixups::PCREL_HI20, p));
    o.add_reloc(t, r(8, RiscvFixups::PCREL_LO12_I, RelocTarget::Here(t, 4)));
    o.add_reloc(t, r(24, RiscvFixups::PCREL_HI20, c));
    o.add_reloc(t, r(28, RiscvFixups::PCREL_LO12_I, RelocTarget::Here(t, 24)));
    o
}

/// 链接验证用的程序：`arch` 为 aarch64 / x86_64 / i386 / riscv64；`main` 为 C 的 `main`，否则裸 `_start`
pub(crate) fn program(arch: &str, main: bool) -> Object {
    match (arch, main) {
        ("aarch64", false) => build_aarch64_program(),
        ("aarch64", true) => build_aarch64_main(),
        ("x86_64", false) => build_x86_64_program(),
        ("x86_64", true) => build_x86_64_main(),
        ("i386", false) => build_i386_program(),
        ("i386", true) => build_i386_main(),
        ("riscv64", false) => build_riscv64_program(),
        ("riscv64", true) => build_riscv64_main(),
        _ => panic!("没有 {arch} 的程序"),
    }
}

#[test]
fn aarch64_programs() {
    emit(Aarch64::new(), &program("aarch64", false), "aarch64");
    emit(Aarch64::new(), &program("aarch64", true), "main_aarch64");
}

#[test]
fn x86_64_programs() {
    emit(X86_64, &program("x86_64", false), "x86_64");
    emit(X86_64, &program("x86_64", true), "main_x86_64");
}

#[test]
fn i386_programs() {
    let bytes = emit(I386, &program("i386", false), "i386");
    assert!(bytes.windows(9).any(|w| w == b".rel.data"));
    emit(I386, &program("i386", true), "main_i386");
}

#[test]
fn riscv64_programs() {
    emit(Riscv::rv64(0), &program("riscv64", false), "riscv64");
    emit(Riscv::rv64(Riscv::FLOAT_ABI_DOUBLE), &program("riscv64", true), "main_riscv64");
}

/// 只有数据的目标文件也能写（节种类齐全）
#[test]
fn sections_present() {
    let o = data_only(&Aarch64::new().layout(), DATA);
    let kinds: Vec<_> = o.sections.iter().map(|s| s.kind).collect();
    assert_eq!(kinds, [SectionKind::Text, SectionKind::ReadOnly, SectionKind::Data]);
}
