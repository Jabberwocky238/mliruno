#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.section`: section directive
///
/// A section operation encloses a region which represents one section in a
/// sections construct. A section op should always be surrounded by an
/// `omp.sections` operation. The section operation may have block args
/// which corespond to the block arguments of the surrounding `omp.sections`
/// operation. This is done to reflect situations where these block arguments
/// represent variables private to each section.
#[mlir::op("omp.section", format = "$region attr-dict", traits(HasParent = [SectionsOp]))]
pub struct SectionOp<'a> {
    pub region: RegionId,
}
