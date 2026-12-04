#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.groupprivate`: groupprivate directive
///
/// The groupprivate directive specifies that variables are replicated, with
/// each group having its own copy.
///
/// This operation takes a symbol reference to a global variable and returns
/// the address of its groupprivate copy. The referenced symbol must exist and
/// must not be a function.
///
/// The optional `device_type` attribute specifies where the groupprivate
/// storage should be allocated (host, nohost, or any).
#[mlir::op("omp.groupprivate", format = "$sym_name (`device_type` $device_type^)? `:` type($gp_addr) attr-dict", results(gp_addr), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("sym_name" = C::FlatSymbolRef, "device_type" = C::DialectCases("omp.device_type", Pick::OneOf(&["any", "host", "nohost"]))))]
pub struct GroupprivateOp<'a> {
    pub sym_name: Attribute<'a>,
    #[attr(dialect = "omp<device_type")]
    pub device_type: Option<Attribute<'a>>,
    pub gp_addr: Type<'a>,
}
