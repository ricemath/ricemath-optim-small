--  Option checks use IEEE comparisons outside SPARK.

generic
   type Real is digits <>;
   with package Types is new Generic_Types (Real);
package Ricemath_Optim_Small.Generic_Options with SPARK_Mode => Off is
   --  Options::validate: each tolerance finite and at least 0, then
   --  max_iter and max_evals at least 1. Errors: Invalid_Input.
   function Validate (O : Types.Options_Type) return Types.Result;
end Ricemath_Optim_Small.Generic_Options;
