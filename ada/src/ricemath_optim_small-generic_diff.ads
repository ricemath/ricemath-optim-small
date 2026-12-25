with Ricemath_Optim_Small.Generic_Linalg;

--  Finite differences use IEEE arithmetic outside SPARK.

generic
   type Real is digits <>;
   with package Types is new Generic_Types (Real);
   with package L is new Generic_Linalg (Real, Types);
package Ricemath_Optim_Small.Generic_Diff with SPARK_Mode => Off is
   type Eval_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Evaluations : Count;

         when False =>
            Error : Types.Error_Type;
      end case;
   end record;
   type Derivative_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value       : Real;
            Evaluations : Count;

         when False =>
            Error : Types.Error_Type;
      end case;
   end record;
   --  Objective (X) returns the value at X (indexes from 0). The procedures
   --  put each coordinate back to its bits before they return.
   type Objective_Access is
     not null access function (X : L.Vector) return Real;
   type Scalar_Access is not null access function (X : Real) return Real;
   --  Formula: central difference, step h = cbrt (eps) |x_j| (cbrt (eps)
   --  when zero), g_j = (f (x + h) - f (x - h)) / ((x + h) - (x - h)).
   --  Units: objective per coordinate. Result: 2 N evaluations. Errors:
   --  Invalid_Input (x, g, in this order), Non_Finite_Value (a sample).
   function Gradient_FD
     (F : Objective_Access; X : in out L.Vector; G : in out L.Vector)
      return Eval_Result
   with Pre => X'First = 0 and then G'First = 0;
   --  Formula: Richardson step on central differences with h and h/2,
   --  step h = (eps^(1/3))^(1/2) |x_j|; g = d2 + (d2 - d1) / 3. Result: 4 N
   --  evaluations. Errors: as Gradient_FD.
   function Gradient_Richardson
     (F : Objective_Access; X : in out L.Vector; G : in out L.Vector)
      return Eval_Result
   with Pre => X'First = 0 and then G'First = 0;
   --  As Gradient_Richardson for one variable: the derivative and 4
   --  evaluations. Errors: Invalid_Input (x), Non_Finite_Value.
   function Derivative_Richardson
     (F : Scalar_Access; X : Real) return Derivative_Result;
   --  Formula: second differences with step eps^(1/4) |x_i|, centred
   --  (4 samples for each pair), written row-major N by N, symmetric.
   --  Result: 1 + 2 N + 4 N (N - 1) / 2 evaluations. Errors: Invalid_Input
   --  (x, hess), Non_Finite_Value.
   function Hessian_FD
     (F : Objective_Access; X : in out L.Vector; Hess : in out L.Vector)
      return Eval_Result
   with Pre => X'First = 0 and then Hess'First = 0;
end Ricemath_Optim_Small.Generic_Diff;
