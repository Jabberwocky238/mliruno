//! A JIT's stencils: template functions (the string attribute `"stencil"`) compiled once to
//! machine code with holes, then only copied and patched.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use super::lir::Function;
use super::{Legal, legalize};
use crate::intrinsics::Intrinsics;
use crate::ir::Error;

/// Where a stencil's code takes a value it only learns when it is copied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoleKind {
    /// Eight bytes, an absolute value (a constant, an address).
    Abs64,
    /// Four bytes, a signed displacement written as is (a frame slot's offset).
    Disp32,
    /// Four bytes, a jump: the target's position minus the end of the four bytes.
    Rel32,
    /// An AArch64 `b`: its low 26 bits take the distance to the target in instructions.
    Branch26,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hole {
    pub at: usize,
    pub kind: HoleKind,
    /// The symbol the template named for it (`@hole.0`, `@slot.1`, `@jump.0`, a runtime function).
    pub name: String,
}

/// Machine code compiled once from one template function, to be copied and patched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stencil {
    pub name: String,
    pub code: Vec<u8>,
    pub holes: Vec<Hole>,
}

impl Stencil {
    /// Appends the code to `out` and returns where it starts; its holes are at `start + hole.at`.
    pub fn stamp(&self, out: &mut Vec<u8>) -> usize {
        let start = out.len();
        out.extend_from_slice(&self.code);
        start
    }

    pub fn abs64(out: &mut [u8], at: usize, value: u64) {
        out[at..at + 8].copy_from_slice(&value.to_le_bytes());
    }

    pub fn disp32(out: &mut [u8], at: usize, value: i32) {
        out[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }

    pub fn branch26(out: &mut [u8], at: usize, target: usize) {
        let words = (target as i64 - at as i64) / 4;
        let mut insn = u32::from_le_bytes([out[at], out[at + 1], out[at + 2], out[at + 3]]);
        insn = (insn & !0x03FF_FFFF) | (words as u32 & 0x03FF_FFFF);
        out[at..at + 4].copy_from_slice(&insn.to_le_bytes());
    }

    pub fn rel32(out: &mut [u8], at: usize, target: usize) {
        let rel = target as i64 - (at as i64 + 4);
        Self::disp32(out, at, i32::try_from(rel).unwrap_or(i32::MAX));
    }
}

/// A backend that emits each template function as a stencil.
pub trait StencilEmit {
    /// The stencils of the template functions of `fs` (the others are left).
    fn stencils(&self, fs: &[Function]) -> Result<Vec<Stencil>, Error>;
}

/// The fast path: templates go through the legalizer and the backend once; afterwards code is
/// only copied and patched.
pub struct Stencils {
    all: Vec<Stencil>,
    by_name: BTreeMap<String, usize>,
}

impl Stencils {
    /// The stencils of the templates `templates` (LLVM IR) for a target of `legal`.
    pub fn compile(templates: &str, legal: &Legal, intrinsics: &Intrinsics<'_>, emit: &dyn StencilEmit) -> Result<Self, Error> {
        let mut m = crate::ir::parse(templates)?;
        intrinsics.check(&mut m)?;
        intrinsics.lower(&mut m, legal)?;
        let fs = legalize(&m, legal, intrinsics)?;
        let all = emit.stencils(&fs)?;
        let by_name = all.iter().enumerate().map(|(i, s)| (s.name.clone(), i)).collect();
        Ok(Self { all, by_name })
    }

    pub fn get(&self, name: &str) -> Option<&Stencil> {
        self.by_name.get(name).map(|&i| &self.all[i])
    }

    pub fn all(&self) -> &[Stencil] {
        &self.all
    }
}
