--  Brent search uses IEEE arithmetic outside SPARK.

generic
   type Real is digits <>;
   with package Types is new Generic_Types (Real);
package Ricemath_Optim_Small.Generic_Brent with SPARK_Mode => Off is
   type Scalar_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Item : Types.Scalar_Type;

         when False =>
            Error : Types.Error_Type;
      end case;
   end record;
   --  Golden and parabolic steps between A and B; stops when
   --  abs (x - mid) <= 2 t1 - (hi - lo) / 2, t1 = xtol_abs + xtol_rel abs x.
   --  X, bounds and xtol_abs use coordinate units; values use objective
   --  units. Errors: Invalid_Input (a, b, then options), Non_Finite_Value
   --  at the first trial, Iteration_Limit with the best point and counts.
   --  Later trials that are not finite count as +inf.
   function Brent_Min
     (Objective : not null access function (X : Real) return Real;
      A, B      : Real;
      Options   : Types.Options_Type) return Scalar_Result;
end Ricemath_Optim_Small.Generic_Brent;
