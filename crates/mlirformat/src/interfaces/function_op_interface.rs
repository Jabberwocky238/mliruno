//! `FunctionOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/FunctionInterfaces.td` defines it.

/// This interfaces provides support for interacting with operations that
/// behave like functions. In particular, these operations:
///
///   - must be symbols, i.e. have the `Symbol` trait.
///   - must have a single region, that may be comprised with multiple blocks,
///     that corresponds to the function body.
///     * when this region is empty, the operation corresponds to an external
///       function.
///     * leading arguments of the first block of the region are treated as
///       function arguments.
///
/// The function, aside from implementing the various interface methods,
/// should have the following ODS arguments:
///
///   - `function_type` (required)
///     * A TypeAttr that holds the signature type of the function.
///
///   - `arg_attrs` (optional)
///     * An ArrayAttr of DictionaryAttr that contains attribute dictionaries
///       for each of the function arguments.
///
///   - `res_attrs` (optional)
///     * An ArrayAttr of DictionaryAttr that contains attribute dictionaries
///       for each of the function results.
///
pub trait FunctionOpInterface<'a>: Op<'a> + SymbolOpInterface<'a> + CallableOpInterface<'a> {
    /// Returns the type of the function.
    ///
    fn get_function_type<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Type<'a> {
        let _ = (ssa, op);
        match crate::Op::prop(self, "function_type") {
            Some(Attribute::Type(t)) => t,
            _ => Type::NoneType,
        }
    }

    /// Set the type of the function. This method should perform an unsafe
    /// modification to the function type; it should not update argument or
    /// result attributes.
    ///
    fn set_function_type_attr(&mut self, type_: Attribute<'a>) {
        let _ = crate::Op::set_prop(self, "function_type", Some(type_));
    }

    /// Returns a clone of the function type with the given argument and
    /// result types.
    ///
    /// Note: The default implementation assumes the function type has
    ///       an appropriate clone method:
    ///         `Type clone(ArrayRef<Type> inputs, ArrayRef<Type> results)`
    ///
    fn clone_type_with<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, inputs: &[Type<'a>], results: &[Type<'a>]) -> Type<'a> {
        let _ = (ssa, op);
        Type::Function(Box::new(mlircontext::FunctionType { inputs: inputs.to_vec(), results: results.to_vec() }))
    }

    /// Verify the contents of the body of this function.
    ///
    /// Note: The default implementation merely checks that if the entry block
    /// exists, it has the same number and type of arguments as the function type.
    ///
    fn verify_body<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Result<(), Error> {
        // the entry block's arguments of the argument types (upstream `verifyBody`)
        let Some(entry) = ssa.regions(op).first().and_then(|r| ssa.blocks(*r).first().copied()) else { return Ok(()) };
        let args: Vec<Type<'a>> = ssa.args(entry).iter().map(|v| ssa.value_type(*v).clone()).collect();
        let want = self.get_argument_types(ssa, op);
        if args.len() != want.len() {
            return Err(Error(alloc::format!("entry block must have {} arguments to match function signature", want.len())));
        }
        match args.iter().zip(&want).position(|(a, w)| a != w) {
            Some(i) => Err(Error(alloc::format!("type of entry block argument #{i}({}) must match the type of the corresponding argument in function signature({})", args[i], want[i]))),
            None => Ok(()),
        }
    }

    /// Verify the type attribute of the function for derived op-specific
    /// invariants.
    ///
    fn verify_type<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Result<(), Error> {
        let _ = (ssa, op);
        Ok(())
    }
}

pub trait FunctionOpInterfaceVisitor<'a> {
    type Out;

    fn visit<T: FunctionOpInterface<'a>>(self, op: &T) -> Self::Out;
}

pub trait FunctionOpInterfaceOps<'a> {
    fn visit_function_op_interface<V: FunctionOpInterfaceVisitor<'a>>(&self, v: V) -> Option<V::Out>;
}

/// The function type of function `op` (`None` when it is not a function)
pub fn function_type_of<'a, O: crate::Registry<'a> + FunctionOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<Type<'a>> {
    struct Get<'s, 'a, O>(&'s SSA<'a, O>, OpId);
    impl<'a, O: crate::Registry<'a>> FunctionOpInterfaceVisitor<'a> for Get<'_, 'a, O> {
        type Out = Type<'a>;
        fn visit<T: FunctionOpInterface<'a>>(self, x: &T) -> Type<'a> {
            x.get_function_type(self.0, self.1)
        }
    }
    ssa.op(op).visit_function_op_interface(Get(ssa, op))
}

/// Whether `op` is a function
pub fn is_function<'a, O: crate::Registry<'a> + FunctionOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    struct Is;
    impl<'a> FunctionOpInterfaceVisitor<'a> for Is {
        type Out = ();
        fn visit<T: FunctionOpInterface<'a>>(self, _: &T) {}
    }
    ssa.op(op).visit_function_op_interface(Is).is_some()
}

/// The type `op`'s function type would be with `inputs` and `results` (`cloneTypeWith`)
pub fn function_type_with<'a, O: crate::Registry<'a> + FunctionOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId, inputs: &[Type<'a>], results: &[Type<'a>]) -> Option<Type<'a>> {
    struct Get<'s, 'x, 'a, O>(&'s SSA<'a, O>, OpId, &'x [Type<'a>], &'x [Type<'a>]);
    impl<'a, O: crate::Registry<'a>> FunctionOpInterfaceVisitor<'a> for Get<'_, '_, 'a, O> {
        type Out = Type<'a>;
        fn visit<T: FunctionOpInterface<'a>>(self, x: &T) -> Type<'a> {
            x.clone_type_with(self.0, self.1, self.2, self.3)
        }
    }
    ssa.op(op).visit_function_op_interface(Get(ssa, op, inputs, results))
}
