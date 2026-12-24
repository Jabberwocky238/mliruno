//! 测试与基准共用：手写的本机机器码，重定位用 ELF 类型号；不需要任何方言

#![allow(dead_code, reason = "测试与基准各用一部分")]

use mlirtarget::{Aarch64, Arch, CodeBlock, CodeReloc, X86_64};

const ARM: bool = cfg!(target_arch = "aarch64");

/// 函数调用：`R_AARCH64_CALL26` / `R_X86_64_PLT32`
const CALL: u32 = if ARM { 283 } else { 4 };
/// 8 字节绝对地址：`R_AARCH64_ABS64` / `R_X86_64_64`
pub const ABS64: u32 = if ARM { 257 } else { 1 };
/// 取数据地址：`R_AARCH64_ADR_PREL_PG_HI21` / `R_X86_64_PC32`
const ADDR: u32 = if ARM { 275 } else { 2 };
/// `R_AARCH64_LDST32_ABS_LO12_NC`
const LO12: u32 = 285;
/// GOT 槽：`R_AARCH64_ADR_GOT_PAGE` / `R_X86_64_GOTPCREL`
const GOT: u32 = if ARM { 311 } else { 9 };
/// `R_AARCH64_LD64_GOT_LO12_NC`
const GOT_LO12: u32 = 312;

/// 本机的架构
pub fn native() -> Arch {
    if ARM { Aarch64::new().into() } else { X86_64.into() }
}

/// 别的架构：代码缓存要拒绝
pub fn foreign() -> Arch {
    if ARM { X86_64.into() } else { Aarch64::new().into() }
}

fn words(w: &[u32]) -> Vec<u8> {
    w.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// `fn() -> i32 { n }` 的字节
pub fn ret_code(n: u16) -> Vec<u8> {
    if ARM {
        // mov w0, #n；ret
        words(&[0x5280_0000 | u32::from(n) << 5, 0xD65F_03C0])
    } else {
        // mov eax, n；ret
        [&[0xB8][..], &u32::from(n).to_le_bytes(), &[0xC3]].concat()
    }
}

/// 函数 `name() -> i32 { n }`
pub fn ret(name: &str, n: u16) -> CodeBlock {
    CodeBlock::new(ret_code(n), 16).symbol(name, 0)
}

/// `fn() -> i32 { callee() + 1 }` 的字节，与 `callee` 那条重定位（偏移从 `base` 算起）
pub fn plus_one_code(base: u64, callee: &str) -> (Vec<u8>, CodeReloc) {
    if ARM {
        // stp x29, x30, [sp, #-16]!；bl callee；add w0, w0, #1；ldp x29, x30, [sp], #16；ret
        (words(&[0xA9BF_7BFD, 0x9400_0000, 0x1100_0400, 0xA8C1_7BFD, 0xD65F_03C0]), CodeReloc::new(base + 4, CALL, callee, 0))
    } else {
        // sub rsp, 8；call callee；add eax, 1；add rsp, 8；ret
        (vec![0x48, 0x83, 0xEC, 8, 0xE8, 0, 0, 0, 0, 0x83, 0xC0, 1, 0x48, 0x83, 0xC4, 8, 0xC3], CodeReloc::new(base + 5, CALL, callee, -4))
    }
}

/// 函数 `name() -> i32 { callee() + 1 }`
pub fn plus_one(name: &str, callee: &str) -> CodeBlock {
    let (code, r) = plus_one_code(0, callee);
    CodeBlock::new(code, 16).symbol(name, 0).reloc(r)
}

/// 函数 `name() -> i32 { data }`
pub fn load(name: &str, data: &str) -> CodeBlock {
    if ARM {
        // adrp x8, data；ldr w0, [x8, :lo12:data]；ret
        CodeBlock::new(words(&[0x9000_0008, 0xB940_0100, 0xD65F_03C0]), 16).symbol(name, 0).reloc(CodeReloc::new(0, ADDR, data, 0)).reloc(CodeReloc::new(4, LO12, data, 0))
    } else {
        // mov eax, [rip + data]；ret
        CodeBlock::new(vec![0x8B, 0x05, 0, 0, 0, 0, 0xC3], 16).symbol(name, 0).reloc(CodeReloc::new(2, ADDR, data, -4))
    }
}

/// 经 GOT 取 `target` 的地址，再执行 `tail`（地址在 aarch64 的 x0、x86-64 的 rax）
fn via_got(target: &str, arm: &[u32], x86: &[u8]) -> (Vec<u8>, Vec<CodeReloc>) {
    if ARM {
        // adrp x0, :got:target；ldr x0, [x0, :got_lo12:target]
        (words(&[&[0x9000_0000, 0xF940_0000], arm].concat()), vec![CodeReloc::new(0, GOT, target, 0), CodeReloc::new(4, GOT_LO12, target, 0)])
    } else {
        // mov rax, [rip + target@GOTPCREL]
        ([&[0x48, 0x8B, 0x05, 0, 0, 0, 0], x86].concat(), vec![CodeReloc::new(3, GOT, target, -4)])
    }
}

/// `name` 的代码后面按 16 对齐接上 `more`；返回块与 `more` 的位置
fn followed_by(name: &str, (mut code, relocs): (Vec<u8>, Vec<CodeReloc>), more: &[u8]) -> (CodeBlock, u64) {
    code.resize(code.len().next_multiple_of(16), 0);
    let at = code.len() as u64;
    code.extend_from_slice(more);
    (relocs.into_iter().fold(CodeBlock::new(code, 16).symbol(name, 0), CodeBlock::reloc), at)
}

/// ldr w0, [x0]；ret　　mov eax, [rax]；ret
fn load_got_code(data: &str) -> (Vec<u8>, Vec<CodeReloc>) {
    via_got(data, &[0xB940_0000, 0xD65F_03C0], &[0x8B, 0x00, 0xC3])
}

/// br x0　　jmp rax
fn call_got_code(callee: &str) -> (Vec<u8>, Vec<CodeReloc>) {
    via_got(callee, &[0xD61F_0000], &[0xFF, 0xE0])
}

/// 函数 `name() -> i32 { data }`，地址经 GOT
pub fn load_got(name: &str, data: &str) -> CodeBlock {
    followed_by(name, load_got_code(data), &[]).0
}

/// 同 [`load_got`]，数据 `v` 就在块尾，`local` 是只在块内用的名字
pub fn load_got_local(name: &str, local: &str, v: i32) -> CodeBlock {
    let (b, at) = followed_by(name, load_got_code(local), &v.to_le_bytes());
    b.local(local, at)
}

/// 函数 `name() -> i32 { callee() }`，地址经 GOT
pub fn call_got(name: &str, callee: &str) -> CodeBlock {
    followed_by(name, call_got_code(callee), &[]).0
}

/// 同 [`call_got`]，`callee() -> i32 { n }` 在同一块里
pub fn call_got_own(name: &str, callee: &str, n: u16) -> CodeBlock {
    let (b, at) = followed_by(name, call_got_code(callee), &ret_code(n));
    b.symbol(callee, at)
}

/// 按 `extern "C" fn() -> i32` 调用地址 `addr`
pub fn call(addr: u64) -> i32 {
    // SAFETY: 测试装进去的都是这个签名的函数
    let f = unsafe { core::mem::transmute::<usize, extern "C" fn() -> i32>(addr as usize) };
    f()
}

pub fn no_host(_: &str) -> Option<u64> {
    None
}
