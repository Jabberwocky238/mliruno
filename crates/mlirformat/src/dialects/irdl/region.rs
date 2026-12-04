#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.region`: Define a region of an operation
///
/// The irdl.region construct defines a set of characteristics
/// that a region of an operation should satify. Each region is named after
/// an identifier.
///
/// These characteristics include constraints for the entry block arguments
/// of the region and the total number of blocks it contains.
/// The number of blocks must be a non-zero and non-negative integer,
/// and it is optional by default.
/// The set of constraints for the entry block arguments may be optional or
/// empty. If no parentheses are provided, the set is assumed to be optional,
/// and the arguments are not constrained in any way. If parentheses are
/// provided with no arguments, it means that the region must have
/// no entry block arguments
///
///
/// Example:
///
/// ```mlir
/// irdl.dialect @example {
///   irdl.operation @op_with_regions {
///       %r0 = irdl.region
///       %r1 = irdl.region()
///       %v0 = irdl.is i32
///       %v1 = irdl.is i64
///       %r2 = irdl.region(%v0, %v1)
///       %r3 = irdl.region with size 3
///
///       irdl.regions(foo: %r0, bar: %r1, baz: %r2, qux: %r3)
///   }
/// }
/// ```
///
/// The above snippet demonstrates an operation named `@op_with_regions`,
/// which is constrained to have four regions.
///
/// * Region `foo` doesn't have any constraints on the arguments
///   or the number of blocks.
/// * Region `bar` should have an empty set of arguments.
/// * Region `baz` should have two arguments of types `i32` and `i64`.
/// * Region `qux` should contain exactly three blocks.
#[mlir::op("irdl.region", format = "``(`(` $entryBlockArgs $constrainedArguments^ `)`)? ``(` ` `with` `size` $numberOfBlocks^)? attr-dict", results(output), traits(HasParent = [OperationOp]), ods("numberOfBlocks" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "constrainedArguments" = C::Unit))]
pub struct RegionOp<'a> {
    #[slot(entry_block_args_ty, name = "entryBlockArgs")]
    pub entry_block_args: Vec<ValueId>,
    #[attr(name = "numberOfBlocks", int = "i32")]
    pub number_of_blocks: Option<Attribute<'a>>,
    #[attr(name = "constrainedArguments")]
    pub constrained_arguments: bool,
    #[dtype(is = "!irdl.attribute")]
    pub entry_block_args_ty: Type<'a>,
    #[dtype(is = "!irdl.region")]
    pub output: Type<'a>,
}
