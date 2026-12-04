//! `OpAsmOpInterface`

use super::*;

// As upstream's `mlir/IR/OpAsmInterface.td` defines it.

/// This interface provides hooks to interact with the AsmPrinter and AsmParser
/// classes.
///
pub trait OpAsmOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Get a special name to use when printing the results of this operation.
    /// The given callback is invoked with a specific result value that starts a
    /// result "pack", and the name to give this result pack. To signal that a
    /// result pack should use the default naming scheme, a None can be passed
    /// in instead of the name.
    ///
    /// For example, if you have an operation that has four results and you want
    /// to split these into three distinct groups you could do the following:
    ///
    /// ```c++
    ///   setNameFn(getResult(0), "first_result");
    ///   setNameFn(getResult(1), "middle_results");
    ///   setNameFn(getResult(3), ""); // use the default numbering.
    /// ```
    ///
    /// This would print the operation as follows:
    ///
    /// ```mlir
    ///   %first_result, %middle_results:2, %0 = "my.op" ...
    /// ```
    ///
    fn get_asm_result_names(&self, cx: &C::Ir<'a>, op: OpId, set_name_fn: &mut dyn FnMut(ValueId, &str));

    /// Get a special name to use when printing the block arguments for a region
    /// immediately nested under this operation.
    ///
    fn get_asm_block_argument_names(&self, cx: &C::Ir<'a>, op: OpId, region: RegionId, set_name_fn: &mut dyn FnMut(ValueId, &str));

    /// Get the name to use for a given block inside a region attached to this
    /// operation.
    ///
    /// For example if this operation has multiple blocks:
    ///
    /// ```mlir
    ///   some.op() ({
    ///     ^bb0:
    ///       ...
    ///     ^bb1:
    ///       ...
    ///   })
    /// ```
    ///
    /// the method will be invoked on each of the blocks allowing the op to
    /// print:
    ///
    /// ```mlir
    ///   some.op() ({
    ///     ^custom_foo_name:
    ///       ...
    ///     ^custom_bar_name:
    ///       ...
    ///   })
    /// ```
    ///
    fn get_asm_block_names(&self, cx: &C::Ir<'a>, op: OpId, set_name_fn: &mut dyn FnMut(BlockId, &str));

    /// Return the default dialect used when printing/parsing operations in
    /// regions nested under this operation. This allows for eliding the dialect
    /// prefix from the operation name, for example it would be possible to omit
    /// the `spirv.` prefix from all operations within a SpirV module if this method
    /// returned `spv`. The default implementation returns an empty string which
    /// is ignored.
    ///
    fn get_default_dialect(&self, cx: &C::Ir<'a>, op: OpId) -> String;
}

impl<C: Context> Interface for dyn OpAsmOpInterface<'static, C> {
    type Dyn<'a> = dyn OpAsmOpInterface<'a, C> + 'a;
}
