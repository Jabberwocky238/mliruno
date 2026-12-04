#!/usr/bin/env python3
"""Copies mlirtarget's `object/` (ELF, Mach-O, COFF writers and the triple's `Target`) into
mlirllvm's `src/object/` (SPEC 3A), its imports rewritten for inside mlirllvm, and `compile`
taking an LLVM IR module (`ir::Module`) instead of an llvm-dialect `Body`. mlirtarget's copy
is left for the 3B side to delete.

usage: object_to_mlirllvm.py   (from the repository's root)
"""
import pathlib

SRC = pathlib.Path('crates/mlirtarget/src/object')
DST = pathlib.Path('crates/mlirllvm/src/object')


def rewrite(name, s):
    def r(a, b):
        nonlocal s
        assert s.count(a) == 1, (name, a)
        s = s.replace(a, b)

    r('use mlirformat::Error;\n', 'use crate::ir::Error;\n')
    if name == 'coff.rs':
        r('use mlirllvm::RelocKind;\n', 'use crate::codegen::RelocKind;\n')
    if name in ('elf.rs', 'macho.rs'):
        r('use mlirllvm::{Linkage, RelocKind};\n', 'use crate::codegen::{Linkage, RelocKind};\n')
    if name != 'mod.rs':
        return s
    # `Compiled`: beside `ir::Module` a compiled module needs its own name
    s = s.replace('pub struct Module {', 'pub struct Compiled {').replace('Result<Module, Error>', 'Result<Compiled, Error>')
    s = s.replace('Ok(Module { code, data })', 'Ok(Compiled { code, data })').replace('module: &Module)', 'module: &Compiled)').replace('m: &Module)', 'm: &Compiled)')
    r('''use mlirllvm::{DataKind, Layout, Legal, Linkage, MachineCode, ModuleData, Pairs, RelocKind, VaList};
use mlirformat::OpId;
use mlirpass::{Body, Emit, OptLevel};
''', '''#[allow(unused_imports, reason = "with no `target.*` feature nothing emits")]
use crate::codegen::{CodeModel, Emit};
use crate::codegen::{DataKind, Layout, Legal, Linkage, MachineCode, ModuleData, OptLevel, Pairs, RelocKind, VaList, legalize};
use crate::intrinsics::Intrinsics;
''')
    r('//! The module is legalized for the target first (`mlirllvm::legalize`).',
      '//! The module is legalized for the target first (`codegen::legalize`).')
    r('/// What the target\'s backend takes (`mlirllvm::legalize`).',
      '/// What the target\'s backend takes (`codegen::legalize`).')
    head = s.index('/// The machine code of every function in `root`')
    tail = s.index('/// An object file of `module` for `target`.')
    s = s[:head] + '''/// The machine code of every function of `m` and its data, for `target` at `level`: the module's
/// intrinsics checked and expanded (`intrinsics`) and the module legalized for the target, on a
/// copy; calls PC-relative where the target has them (`CodeModel::Small`); the functions are
/// compiled on `x`.
pub fn compile<X: moremath::Executor + Sync>(m: &crate::ir::Module, intrinsics: &Intrinsics<'_>, target: Target, level: OptLevel, x: &X) -> Result<Compiled, Error> {
    let mut legal = target.legal();
    // NEON vectors through the DAG selector (the fast selector of `O0` takes the lanes)
    legal.vectors = target.arch == Arch::AArch64 && level != OptLevel::O0;
    let layout = Layout::new(m.datalayout.as_deref().unwrap_or(""), legal.ptr_bits, &m.types);
    let data = ModuleData::of(m, &layout)?;
    let mut m = m.clone();
    intrinsics.check(&mut m)?;
    intrinsics.lower(&mut m, &legal)?;
    #[allow(unused_variables, reason = "with no `target.*` feature nothing emits")]
    let fs = legalize(&m, &legal, intrinsics)?;
    let code = match target.arch {
        #[cfg(feature = "target.x86_64")]
        Arch::X86_64 => crate::codegen::X86_64Emit { level, code_model: CodeModel::Small, darwin: target.format == Format::MachO }.emit(&fs, x),
        #[cfg(feature = "target.aarch64")]
        Arch::AArch64 => crate::codegen::AArch64Emit { level, code_model: CodeModel::Small, apple: target.format == Format::MachO }.emit(&fs, x),
        #[cfg(feature = "target.x86")]
        Arch::X86 => crate::codegen::X86Emit { optimism: level.into() }.emit(&fs, x),
        #[cfg(feature = "target.mips32")]
        Arch::Mips32 => crate::codegen::Mips32Emit { optimism: level.into() }.emit(&fs, x),
        #[cfg(feature = "target.mips64")]
        Arch::Mips64 => crate::codegen::Mips64Emit { optimism: level.into() }.emit(&fs, x),
        #[cfg(feature = "target.riscv32")]
        Arch::Riscv32 => crate::codegen::Riscv32Emit { optimism: level.into() }.emit(&fs, x),
        #[allow(unreachable_patterns, reason = "one arm per `target.*` feature")]
        arch => Err(Error(format!("the {arch:?} backend is not built in (its `target.*` feature)"))),
    }?;
    Ok(Compiled { code, data })
}

''' + s[tail:]
    return s


def main():
    DST.mkdir(exist_ok=True)
    for name in ('mod.rs', 'elf.rs', 'macho.rs', 'coff.rs'):
        s = (SRC / name).read_text()
        (DST / name).write_text(rewrite(name, s))


main()
