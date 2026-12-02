//! The GPUs' machine code and images, written from their dialects (`crate::dialects`): one way, as
//! `mlirbytecode`'s `Write` formats that have no `Read`.

mod agx;
mod apple9;
mod image;
mod rdna2;

pub use agx::{AgxCode, AgxImage, AgxIsa, AgxRecord, AgxWriter};
pub use apple9::{Apple9Code, Apple9Isa, Apple9Writer};
pub use image::{Hole, Image, ImageTarget, ImageWriter, Pack, Segment, Template};
pub use rdna2::{Rdna2Code, Rdna2Image, Rdna2Isa, Rdna2Pm4, Rdna2Words, Rdna2Writer};

/// mlirbytecode's built-in formats and the GPUs' writers
pub fn binaries() -> mlirbytecode::Binaries {
    let mut b = mlirbytecode::Binaries::builtin();
    b.writes(Apple9Writer).writes(AgxWriter).writes(Rdna2Writer);
    b
}
