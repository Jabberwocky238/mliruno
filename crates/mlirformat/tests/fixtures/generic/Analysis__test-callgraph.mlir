"builtin.module"() ({
  "func.func"() <{function_type = (() -> ()) -> (), sym_name = "foo"}> ({
  ^bb0(%arg1: () -> ()):
    "func.call_indirect"(%arg1) : (() -> ()) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (() -> ()) -> (), sym_name = "bar"}> ({
  ^bb0(%arg0: () -> ()):
    "func.call_indirect"(%arg0) : (() -> ()) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {test.name = "SCC"} : () -> ()
