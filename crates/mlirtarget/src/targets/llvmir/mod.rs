//! LLVM IR: an llvm-dialect module written as `.ll` text, as `mlir-translate --mlir-to-llvmir`
//! does (`export`). One way: reading `.ll` is mlirllvm's.

mod export;

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;

use mlirformat::{Error, Operation};

use crate::{Pool, Write};

/// LLVM IR text: `.ll` files.
#[derive(Default)]
pub struct LlvmIrFormat;

impl LlvmIrFormat {
    /// A `builtin.module` of llvm-dialect ops as LLVM IR.
    pub fn source(ir: &mlirformat::Ir<'_>, op: &Operation<'_>) -> Result<String, Error> {
        export::export(ir, op)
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
