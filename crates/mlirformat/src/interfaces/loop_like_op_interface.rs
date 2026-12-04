//! `LoopLikeOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/LoopLikeInterface.td` defines it.

/// Contains helper functions to query properties and perform transformations
/// of a loop. Operations that implement this interface will be considered by
/// loop-invariant code motion.
///
/// Loop-carried variables can be exposed through this interface. There are
/// 3 components to a loop-carried variable.
/// - The "region iter_arg" is the block argument of the entry block that
///   represents the loop-carried variable in each iteration.
/// - The "init value" is an operand of the loop op that serves as the initial
///   region iter_arg value for the first iteration (if any).
/// - The "yielded" value is the value that is forwarded from one iteration to
///   serve as the region iter_arg of the next iteration.
///
/// If one of the respective interface methods is implemented, so must the other
/// two. The interface verifier ensures that the number of region iter_args,
/// init values and yielded values match. Note: the types are not required to
/// strictly match; if the op also implements `RegionBranchOpInterface`, type
/// compatibility is deferred to that interface's `areTypesCompatible` hook.
///
/// Optionally, "loop results" can be exposed through this interface. These are
/// the values that are returned from the loop op when there are no more
/// iterations. The number and types of the loop results must match with the
/// region iter_args. Note: Loop results are optional because some loops
/// (e.g., `scf.while`) may produce results that do match 1-to-1 with the
/// region iter_args.
///
pub trait LoopLikeOpInterface<'a>: Op<'a> {
    /// Returns true if the given value is defined outside of the loop.
    /// A sensible implementation could be to check whether the value's defining
    /// operation lies outside of the loops body region. If the loop uses
    /// explicit capture of dependencies, an implementation could check whether
    /// the value corresponds to a captured dependency.
    ///
    fn is_defined_outside_of_loop<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, value: ValueId) -> bool;

    /// Returns the regions that make up the body of the loop and should be
    /// inspected for loop-invariant operations.
    ///
    fn get_loop_regions<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<RegionId>;

    /// Moves the given loop-invariant operation out of the loop.
    ///
    fn move_out_of_loop<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, op_: OpId);

    /// Return all induction variables, if they exist. If the op has no notion of
    /// induction variable, then return std::nullopt. If it does have
    /// a notion but an instance doesn't have induction variables, then
    /// return empty vector.
    ///
    fn get_loop_induction_vars<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<ValueId>>;

    /// Return all lower bounds, if they exist. If the op has no notion of
    /// lower bounds, then return std::nullopt. If it does have
    /// a notion but an instance doesn't have lower bounds, then
    /// return empty vector.
    ///
    fn get_loop_lower_bounds<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<Ofr>>;

    /// Return all steps, if they exist. If the op has no notion of
    /// steps, then return std::nullopt. If it does have
    /// a notion but an instance doesn't have steps, then
    /// return empty vector.
    ///
    fn get_loop_steps<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<Ofr>>;

    /// Return all upper bounds, if they exist. If the op has no notion of
    /// lower bounds, then return std::nullopt. If it does have
    /// a notion but an instance doesn't have lower bounds, then
    /// return empty vector.
    ///
    fn get_loop_upper_bounds<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<Ofr>>;

    /// Return the mutable "init" operands that are used as initialization
    /// values for the region "iter_args" of this loop.
    ///
    fn get_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<Operand>;

    /// Return the region "iter_args" (block arguments) that correspond to the
    /// "init" operands. If the op has multiple regions, return the
    /// corresponding block arguments of the entry region.
    ///
    fn get_region_iter_args<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<ValueId>;

    /// Return the mutable operand range of values that are yielded to the next
    /// iteration by the loop terminator.
    ///
    /// For loop operations that dont yield a value, this should return
    /// std::nullopt.
    ///
    fn get_yielded_values_mutable<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<Operand>>;

    /// Return the range of results that are return from this loop and
    /// correspond to the "init" operands.
    ///
    /// Note: This interface method is optional. If loop results are not
    /// exposed via this interface, "std::nullopt" should be returned.
    /// Otherwise, the number and types of results must match with the
    /// region iter_args, inits and yielded values that are exposed via this
    /// interface. If loop results are exposed but this loop op has no
    /// loop-carried variables, an empty result range (and not "std::nullopt")
    /// should be returned.
    ///
    fn get_loop_results<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<ValueId>>;

    /// Compute the static trip count if possible.
    ///
    fn get_static_trip_count<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<ApInt>;

    /// Check if the given type is supported as a loop induction variable.
    /// By default, only IndexType is supported.
    ///
    fn is_valid_induction_var_type<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, type_: Type<'a>) -> bool;

    /// Update the loop lower bounds. Returns failure if the loop doesn't
    /// support updating bounds or if the number of bounds doesn't match.
    ///
    fn set_loop_lower_bounds<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, bounds: &[Ofr]) -> Result<(), Error>;

    /// Update the loop upper bounds. Returns failure if the loop doesn't
    /// support updating bounds or if the number of bounds doesn't match.
    ///
    fn set_loop_upper_bounds<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, bounds: &[Ofr]) -> Result<(), Error>;

    /// Update the loop steps. Returns failure if the loop doesn't support
    /// updating steps or if the number of steps doesn't match.
    ///
    fn set_loop_steps<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, steps: &[Ofr]) -> Result<(), Error>;
}
