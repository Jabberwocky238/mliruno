#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xevm.memfence`: Work-item's memory fence.
///
/// This operation ensures that all prior memory accesses of this
/// work-item to `addrspace` are visible to all other work-items in `scope`.
/// Parameters description:
///   * `scope` - specify the memory scope at which all other work-items should observe
///     memory operations prior to the fence.
///   * `addrspace` - specify the address space of work-item's memory accesses
///     to be affected by the fence.
#[mlir::op("xevm.memfence", format = "prop-dict attr-dict", ods("scope" = C::DialectCases("xevm.mem_scope", Pick::OneOf(&["lane", "subgroup", "workgroup", "cluster", "device", "system"])), "addrspace" = C::DialectCases("xevm.addr_space", Pick::OneOf(&["private", "global", "constant", "shared", "generic"]))))]
pub struct MemfenceOp<'a> {
    #[attr(dialect = "xevm.mem_scope")]
    pub scope: Attribute<'a>,
    #[attr(dialect = "xevm.addr_space", default = "<generic>")]
    pub addrspace: Option<Attribute<'a>>,
}
