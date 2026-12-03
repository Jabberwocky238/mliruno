//! GLSL: a `spirv.module` written as GLSL 4.50 for Vulkan (`SpirvGlsl`, one way: this crate's), and
//! GLSL source read into a body (`GlslReader`). Reading and writing GLSL source both ways
//! (`GlslFormat`) is mlirbytecode's.

mod spirv;

use mlirbytecode::GlslFormat;
pub use spirv::SpirvGlsl;

use alloc::string::String;

use mlirformat::glsl::GlslStage;
use mlirformat::{Error, Item, OpId};

use crate::{Body, Emit, Shift};

/// Reads GLSL source into a body: the `glsl.shader` op goes at the end of the body's top block
pub struct GlslReader;

impl GlslReader {
    pub fn read<X: moremath::Executor + Sync>(body: &mut Body<'_>, src: &str, stage: GlslStage, x: &X) -> Result<OpId, Error> {
        let module = GlslFormat::read_in(src, stage, body.ctx.opt)?;
        let sub = Body::import(body.ctx, module, x)?;
        let shader = sub.first_op(sub.top_block(sub.root)).ok_or_else(|| Error::from("glsl: no shader was read"))?;
        let moved = shader.shift(&body.absorb(sub));
        body.detach(moved);
        let top = body.top_block(body.root);
        body.insert(moved, top, None);
        Ok(moved)
    }
}

impl Emit for SpirvGlsl {
    type Output = String;

    fn emit<X: moremath::Executor + Sync>(&self, body: &Body<'_>, op: OpId, x: &X) -> Result<String, Error> {
        let m = body.operation(op, x);
        let Some(Item::Op(o)) = m.items.first() else { return Err(Error::from("glsl: no op to write")) };
        SpirvGlsl::text(&m.ir, o)
    }
}
