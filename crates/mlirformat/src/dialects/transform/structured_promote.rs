#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Promotes the specified operands of the target into a separate memory buffer.
///
/// At this point, this transform does not allow customizing alloc/dealloc
/// functions nor the behavior on copy in/out operations.
///
/// #### Return modes
///
/// This operation applies to a single Linalg op that satisfies the
/// `promoteSubviewsPrecondition`, otherwise it fails.
///
/// If the operations referred to by the `target` handle promote
/// properly, the transform succeeds.
///
/// When successful, the return handle points to the $target operation that
/// was modified inplace.
#[mlir::op("transform.structured.promote", format = "$target attr-dict `:` custom<SemiFunctionType>(type($target), type($transformed), \"false\")", results(transformed))]
pub struct PromoteOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(default = "[]")]
    pub operands_to_promote: Option<Attribute<'a>>,
    #[attr(default = "[]")]
    pub use_full_tile_buffers: Option<Attribute<'a>>,
    pub use_full_tiles_by_default: bool,
    pub use_original_subview_size: bool,
    pub use_alloca: bool,
    pub memory_space: Option<Attribute<'a>>,
    pub mapping: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}
