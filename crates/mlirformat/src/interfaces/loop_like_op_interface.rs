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
    fn is_defined_outside_of_loop<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, value: ValueId) -> bool {
        // `value`'s owner (the op it is a result of, or whose region has its block) not `op` or
        // inside it
        let owner = match ssa.def(value) {
            mlircontext::Def::Result(o, _) => ssa.parent_op(o),
            mlircontext::Def::Arg(b, _) => ssa.block_parent_op(b),
            mlircontext::Def::Forward => None,
        };
        let _ = self;
        owner.is_none_or(|o| o != op && !ssa.ancestors(o).any(|a| a == op))
    }

    /// Returns the regions that make up the body of the loop and should be
    /// inspected for loop-invariant operations.
    ///
    fn get_loop_regions<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<RegionId>;

    /// Moves the given loop-invariant operation out of the loop.
    ///
    /// mlirformat: an associated function on the mutable SSA (it changes the IR); upstream's
    /// default, `op_` moved right before the loop
    fn move_out_of_loop<O: crate::Registry<'a>>(ssa: &mut SSA<'a, O>, op: OpId, op_: OpId)
    where
        Self: Sized,
    {
        ssa.move_op(op_, mlircontext::At::Before(op));
    }

    /// Return all induction variables, if they exist. If the op has no notion of
    /// induction variable, then return std::nullopt. If it does have
    /// a notion but an instance doesn't have induction variables, then
    /// return empty vector.
    ///
    fn get_loop_induction_vars<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<ValueId>> {
        let _ = (ssa, op);
        None
    }

    /// Return all lower bounds, if they exist. If the op has no notion of
    /// lower bounds, then return std::nullopt. If it does have
    /// a notion but an instance doesn't have lower bounds, then
    /// return empty vector.
    ///
    fn get_loop_lower_bounds<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<Ofr>> {
        let _ = (ssa, op);
        None
    }

    /// Return all steps, if they exist. If the op has no notion of
    /// steps, then return std::nullopt. If it does have
    /// a notion but an instance doesn't have steps, then
    /// return empty vector.
    ///
    fn get_loop_steps<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<Ofr>> {
        let _ = (ssa, op);
        None
    }

    /// Return all upper bounds, if they exist. If the op has no notion of
    /// lower bounds, then return std::nullopt. If it does have
    /// a notion but an instance doesn't have lower bounds, then
    /// return empty vector.
    ///
    fn get_loop_upper_bounds<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<Ofr>> {
        let _ = (ssa, op);
        None
    }

    /// Return the mutable "init" operands that are used as initialization
    /// values for the region "iter_args" of this loop.
    ///
    fn get_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<Operand> {
        let _ = (ssa, op);
        Vec::new()
    }

    /// Return the region "iter_args" (block arguments) that correspond to the
    /// "init" operands. If the op has multiple regions, return the
    /// corresponding block arguments of the entry region.
    ///
    fn get_region_iter_args<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<ValueId> {
        let _ = (ssa, op);
        Vec::new()
    }

    /// Return the mutable operand range of values that are yielded to the next
    /// iteration by the loop terminator.
    ///
    /// For loop operations that dont yield a value, this should return
    /// std::nullopt.
    ///
    fn get_yielded_values_mutable<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<Operand>> {
        let _ = (ssa, op);
        None
    }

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
    fn get_loop_results<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<ValueId>> {
        let _ = (ssa, op);
        None
    }

    /// Compute the static trip count if possible.
    ///
    fn get_static_trip_count<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<ApInt> {
        let _ = (ssa, op);
        None
    }

    /// Check if the given type is supported as a loop induction variable.
    /// By default, only IndexType is supported.
    ///
    fn is_valid_induction_var_type<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, type_: Type<'a>) -> bool {
        // upstream's default: integers and index
        let _ = (ssa, op);
        matches!(type_, Type::Index) || type_.int_width().is_some()
    }

    /// Update the loop lower bounds. Returns failure if the loop doesn't
    /// support updating bounds or if the number of bounds doesn't match.
    ///
    /// mlirformat: an associated function on the mutable SSA (it changes the IR); upstream's
    /// default, not supported
    fn set_loop_lower_bounds<O: crate::Registry<'a>>(ssa: &mut SSA<'a, O>, op: OpId, bounds: &[Ofr]) -> Result<(), Error>
    where
        Self: Sized,
    {
        let _ = bounds;
        Err(Error(alloc::format!("'{}' op does not support `set_loop_lower_bounds`", ssa.name(op))))
    }

    /// Update the loop upper bounds. Returns failure if the loop doesn't
    /// support updating bounds or if the number of bounds doesn't match.
    ///
    /// mlirformat: an associated function on the mutable SSA (it changes the IR); upstream's
    /// default, not supported
    fn set_loop_upper_bounds<O: crate::Registry<'a>>(ssa: &mut SSA<'a, O>, op: OpId, bounds: &[Ofr]) -> Result<(), Error>
    where
        Self: Sized,
    {
        let _ = bounds;
        Err(Error(alloc::format!("'{}' op does not support `set_loop_upper_bounds`", ssa.name(op))))
    }

    /// Update the loop steps. Returns failure if the loop doesn't support
    /// updating steps or if the number of steps doesn't match.
    ///
    /// mlirformat: an associated function on the mutable SSA (it changes the IR); upstream's
    /// default, not supported
    fn set_loop_steps<O: crate::Registry<'a>>(ssa: &mut SSA<'a, O>, op: OpId, steps: &[Ofr]) -> Result<(), Error>
    where
        Self: Sized,
    {
        let _ = steps;
        Err(Error(alloc::format!("'{}' op does not support `set_loop_steps`", ssa.name(op))))
    }
}

pub trait LoopLikeOpInterfaceVisitor<'a> {
    type Out;

    fn visit<T: LoopLikeOpInterface<'a>>(self, op: &T) -> Self::Out;
}

pub trait LoopLikeOpInterfaceOps<'a> {
    fn visit_loop_like_op_interface<V: LoopLikeOpInterfaceVisitor<'a>>(&self, v: V) -> Option<V::Out>;
}

/// What a loop is, as its `LoopLikeOpInterface` says (`None` from `loop_like` for an op that is
/// not a loop)
#[derive(Debug, Clone, PartialEq)]
pub struct LoopParts {
    pub regions: Vec<RegionId>,
    pub induction_vars: Option<Vec<ValueId>>,
    pub lower_bounds: Option<Vec<Ofr>>,
    pub upper_bounds: Option<Vec<Ofr>>,
    pub steps: Option<Vec<Ofr>>,
    pub inits: Vec<Operand>,
    pub region_iter_args: Vec<ValueId>,
    pub yielded: Option<Vec<Operand>>,
    pub results: Option<Vec<ValueId>>,
    pub static_trip_count: Option<ApInt>,
}

/// `op`'s `LoopLikeOpInterface`, `None` when it is not a loop
pub fn loop_like<'a, O: crate::Registry<'a> + LoopLikeOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<LoopParts> {
    struct Get<'s, 'a, O>(&'s SSA<'a, O>, OpId);
    impl<'a, O: crate::Registry<'a>> LoopLikeOpInterfaceVisitor<'a> for Get<'_, 'a, O> {
        type Out = LoopParts;
        fn visit<T: LoopLikeOpInterface<'a>>(self, x: &T) -> LoopParts {
            let (ssa, op) = (self.0, self.1);
            LoopParts {
                regions: x.get_loop_regions(ssa, op),
                induction_vars: x.get_loop_induction_vars(ssa, op),
                lower_bounds: x.get_loop_lower_bounds(ssa, op),
                upper_bounds: x.get_loop_upper_bounds(ssa, op),
                steps: x.get_loop_steps(ssa, op),
                inits: x.get_inits_mutable(ssa, op),
                region_iter_args: x.get_region_iter_args(ssa, op),
                yielded: x.get_yielded_values_mutable(ssa, op),
                results: x.get_loop_results(ssa, op),
                static_trip_count: x.get_static_trip_count(ssa, op),
            }
        }
    }
    ssa.op(op).visit_loop_like_op_interface(Get(ssa, op))
}

/// Whether `value` is defined outside loop `op` (`None` when `op` is not a loop)
pub fn is_defined_outside_of_loop<'a, O: crate::Registry<'a> + LoopLikeOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId, value: ValueId) -> Option<bool> {
    struct Get<'s, 'a, O>(&'s SSA<'a, O>, OpId, ValueId);
    impl<'a, O: crate::Registry<'a>> LoopLikeOpInterfaceVisitor<'a> for Get<'_, 'a, O> {
        type Out = bool;
        fn visit<T: LoopLikeOpInterface<'a>>(self, x: &T) -> bool {
            x.is_defined_outside_of_loop(self.0, self.1, self.2)
        }
    }
    ssa.op(op).visit_loop_like_op_interface(Get(ssa, op, value))
}
