//! LLVM IR (`.ll` text) read into the llvm dialect and written from it, as `mlir-translate
//! --import-llvm` / `--mlir-to-llvmir` do: `read` parses LLVM IR (`parse`) and writes the
//! module as llvm-dialect MLIR (`import`), which mlirformat parses; `write` walks an llvm-dialect
//! module and prints LLVM IR (`export`).

mod bitcode;
mod export;
mod import;
mod lex;
mod parse;

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;

use mlirformat::{Error, MlirOpt, Operation};

use crate::{Pool, Read, Write};

/// LLVM IR text: `.ll` files.
pub struct LlvmIrFormat {
    opt: MlirOpt,
}

impl Default for LlvmIrFormat {
    fn default() -> Self {
        Self { opt: MlirOpt::upstream() }
    }
}

impl LlvmIrFormat {
    /// LLVM IR as llvm-dialect MLIR text.
    pub fn to_mlir(src: &str) -> Result<String, Error> {
        let toks = lex::lex(src)?;
        let module = parse::Parser::new(toks).module()?;
        import::import(&module)
    }

    /// LLVM IR as a `builtin.module` of llvm-dialect ops.
    pub fn read_source(&self, src: &str) -> Result<mlirformat::Module<'static>, Error> {
        let text = Self::to_mlir(src)?;
        let op = self.opt.parse_op(&text).map_err(|e| Error(alloc::format!("llvm ir: the imported module does not parse: {e}")))?;
        Ok(mlirformat::IntoStatic::into_static(op))
    }

    /// A `builtin.module` of llvm-dialect ops as LLVM IR.
    pub fn source(ir: &mlirformat::Ir<'_>, op: &Operation<'_>) -> Result<String, Error> {
        export::export(ir, op)
    }
}

impl Read for LlvmIrFormat {
    fn name(&self) -> &'static str {
        "llvm-ir"
    }

    fn recognizes(&self, bytes: &[u8]) -> bool {
        let Ok(s) = core::str::from_utf8(bytes) else { return false };
        s.lines().map(str::trim_start).filter(|l| !l.is_empty() && !l.starts_with(';')).take(4).any(|l| {
            l.starts_with("source_filename")
                || l.starts_with("target datalayout")
                || l.starts_with("target triple")
                || l.starts_with("define ")
                || l.starts_with("declare ")
                || l.starts_with("module asm ")
                // a global (`@g = ...`), a comdat (`$c = comdat any`), a named type (`%T = type`)
                || l.starts_with('@')
                || l.starts_with('$')
                || (l.starts_with('%') && l.contains("= type"))
                // named metadata (`!llvm.ident = !{!0}`), not an MLIR type alias (`!t = !llvm.ptr`)
                || (l.starts_with('!') && l.split_once('=').is_some_and(|(_, r)| { let r = r.trim_start(); r.starts_with("!{") || r.starts_with("distinct ") || r.starts_with("!DI") }))
        })
    }

    fn read(&self, bytes: &[u8], _pool: &dyn Pool) -> Result<mlirformat::Module<'static>, Error> {
        let src = core::str::from_utf8(bytes).map_err(|_| Error(String::from("llvm ir: the source is not UTF-8")))?;
        self.read_source(src)
    }
}

impl Write for LlvmIrFormat {
    fn name(&self) -> &'static str {
        "llvm-ir"
    }

    fn write(&self, ir: &mlirformat::Ir<'_>, op: &Operation<'_>, _pool: &dyn Pool) -> Result<Vec<u8>, Error> {
        Ok(Self::source(ir, op)?.into_bytes())
    }
}

/// LLVM bitcode: `.bc` files (or bitcode in its wrapper header).
pub struct LlvmBitcodeFormat {
    opt: MlirOpt,
}

impl Default for LlvmBitcodeFormat {
    fn default() -> Self {
        Self { opt: MlirOpt::upstream() }
    }
}

impl LlvmBitcodeFormat {
    /// Bitcode as LLVM IR text (what `llvm-dis` prints, near enough to read back).
    pub fn to_mlir(bytes: &[u8]) -> Result<String, Error> {
        let module = bitcode::read(bytes)?;
        import::import(&module)
    }

    /// An llvm-dialect `builtin.module` as bitcode.
    pub fn bitcode(ir: &mlirformat::Ir<'_>, op: &Operation<'_>) -> Result<Vec<u8>, Error> {
        let text = export::export(ir, op)?;
        let module = parse::Parser::new(lex::lex(&text)?).module()?;
        bitcode::write(&module)
    }

    /// LLVM IR text as bitcode, and back: what `llvm-as` / `llvm-dis` do, through the same module.
    pub fn assemble(src: &str) -> Result<Vec<u8>, Error> {
        let module = parse::Parser::new(lex::lex(src)?).module()?;
        bitcode::write(&module)
    }
}

impl Read for LlvmBitcodeFormat {
    fn name(&self) -> &'static str {
        "llvm-bc"
    }

    fn recognizes(&self, bytes: &[u8]) -> bool {
        bitcode::payload(bytes).is_some()
    }

    fn read(&self, bytes: &[u8], _pool: &dyn Pool) -> Result<mlirformat::Module<'static>, Error> {
        self.read_bitcode(bytes)
    }
}

impl LlvmBitcodeFormat {
    /// Bitcode as a `builtin.module` of llvm-dialect ops.
    pub fn read_bitcode(&self, bytes: &[u8]) -> Result<mlirformat::Module<'static>, Error> {
        let text = Self::to_mlir(bytes)?;
        let op = self.opt.parse_op(&text).map_err(|e| Error(alloc::format!("llvm bitcode: the imported module does not parse: {e}")))?;
        Ok(mlirformat::IntoStatic::into_static(op))
    }
}

impl Write for LlvmBitcodeFormat {
    fn name(&self) -> &'static str {
        "llvm-bc"
    }

    fn write(&self, ir: &mlirformat::Ir<'_>, op: &Operation<'_>, _pool: &dyn Pool) -> Result<Vec<u8>, Error> {
        Self::bitcode(ir, op)
    }
}

/// `bytes` as an MLIR string literal (`"..."`, `\XX` for what is not printable).
pub(crate) fn mlir_str(bytes: &[u8]) -> String {
    let mut s = String::from("\"");
    for &b in bytes {
        match b {
            b'"' => s.push_str("\\\""),
            b'\\' => s.push_str("\\\\"),
            0x20..=0x7e => s.push(b as char),
            _ => {
                let _ = write!(s, "\\{b:02X}");
            }
        }
    }
    s.push('"');
    s
}

/// `@name`, quoted unless it is a bare identifier.
pub(crate) fn mlir_symbol(name: &str) -> String {
    let bare = name.bytes().next().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_') && name.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b'.'));
    if bare { alloc::format!("@{name}") } else { alloc::format!("@{}", mlir_str(name.as_bytes())) }
}

/// An LLVM IR name (after `%` / `@`), quoted unless every character may stand bare.
pub(crate) fn quote_name(name: &str) -> String {
    let bare = !name.is_empty() && name.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'$' | b'.' | b'_')) && !name.as_bytes()[0].is_ascii_digit()
        || (!name.is_empty() && name.bytes().all(|c| c.is_ascii_digit()));
    if bare {
        String::from(name)
    } else {
        let mut s = String::from("\"");
        for &b in name.as_bytes() {
            if b == b'"' || b == b'\\' || !(0x20..=0x7e).contains(&b) {
                let _ = write!(s, "\\{b:02X}");
            } else {
                s.push(b as char);
            }
        }
        s.push('"');
        s
    }
}
