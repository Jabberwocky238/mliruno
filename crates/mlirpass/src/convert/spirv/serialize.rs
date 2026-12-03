use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{Error, Item, Module};

use crate::{Body, Ctx, Emit, OpId};
use mlirbytecode::{SpirvReader, SpirvWriter};

/// A `spirv.module` as SPIR-V words and back (as `mlir-translate
/// --serialize-spirv` / `--deserialize-spirv`)
#[derive(Debug, Clone, Copy)]
pub struct SpirvBinary {
    /// `OpName`s for the module's symbols
    pub symbol_names: bool,
    /// Read selections and loops back into `spirv.mlir.selection` / `spirv.mlir.loop`; without
    /// it blocks stay a plain graph, which also reads a loop left early
    pub structurize: bool,
}

impl Default for SpirvBinary {
    fn default() -> Self {
        Self { symbol_names: true, structurize: true }
    }
}

impl SpirvBinary {
    /// A terminator's attribute naming the block a selection merges at
    pub const SELECTION_MERGE: &'static str = SpirvWriter::SELECTION_MERGE;

    pub fn bytes(words: &[u32]) -> Vec<u8> {
        SpirvWriter::bytes(words)
    }

    /// The `spirv.module` SPIR-V `bytes` hold, as a body of its own
    pub fn read<'a, X: moremath::Executor + Sync>(&self, ctx: Ctx<'a>, bytes: &[u8], x: &X) -> Result<Body<'a>, Error> {
        let op = SpirvReader { structurize: self.structurize }.read_in(bytes, ctx.opt)?;
        Body::import(ctx, Module { items: vec![Item::Op(op)] }, x)
    }
}

impl Emit for SpirvBinary {
    type Output = Vec<u32>;

    fn emit<X: moremath::Executor + Sync>(&self, body: &Body<'_>, op: OpId, _: &X) -> Result<Vec<u32>, Error> {
        SpirvWriter { symbol_names: self.symbol_names }.words(&body.operation(op))
    }
}
