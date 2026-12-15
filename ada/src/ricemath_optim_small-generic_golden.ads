--  Golden-section search uses IEEE arithmetic outside SPARK.

generic
   type Real is digits <>;
   with package Types is new Generic_Types (Real);
package Ricemath_Optim_Small.Generic_Golden with SPARK_Mode => Off is
   type Scalar_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Item : Types.Scalar_Type;

         when False =>
            Error : Types.Error_Type;
      end case;
   end record;
   --  Shrink by 1-g, g=(3-sqrt(5))/2, until hi-lo <= 2*(xa+xr*abs(x)).
   --  X, bounds and xa use coordinate units; values use objective units.
   --  Errors: Invalid_Input (a, b, then options), Non_Finite_Value when
   --  both first values fail, Iteration_Limit with the best point and counts.
   function Golden
     (Objective : not null access function (X : Real) return Real;
      A, B      : Real;
      Options   : Types.Options_Type) return Scalar_Result;
end Ricemath_Optim_Small.Generic_Golden;
