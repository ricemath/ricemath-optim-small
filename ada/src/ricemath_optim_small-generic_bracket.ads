--  Bracket search uses IEEE arithmetic outside SPARK.

generic
   type Real is digits <>;
   with package Types is new Generic_Types (Real);
package Ricemath_Optim_Small.Generic_Bracket with SPARK_Mode => Off is
   type Bracket_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Item : Types.Bracket_Type;

         when False =>
            Error : Types.Error_Type;
      end case;
   end record;
   --  Downhill growth: c = b + phi (b - a), phi = 1.618033988749895.
   --  A, B, X use coordinate units; values use objective units.
   --  Errors: Invalid_Input (a, b, then options), Non_Finite_Value when
   --  f(a) is not finite, Iteration_Limit (0 iterations) at max_evals or
   --  when the next c is not finite.
   function Bracket_Min
     (Objective : not null access function (X : Real) return Real;
      A, B      : Real;
      Options   : Types.Options_Type) return Bracket_Result;
end Ricemath_Optim_Small.Generic_Bracket;
