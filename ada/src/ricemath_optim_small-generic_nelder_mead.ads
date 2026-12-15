--  Nelder-Mead uses IEEE arithmetic outside SPARK.

generic
   type Real is digits <>;
   with package Types is new Generic_Types (Real);
package Ricemath_Optim_Small.Generic_Nelder_Mead with SPARK_Mode => Off is
   type Vector is array (Natural range <>) of Real;
   type Fit_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Item : Types.Minimum_Type;

         when False =>
            Error : Types.Error_Type;
      end case;
   end record;
   --  Objective (X) returns the value at the point X (indexes from 0).
   type Objective_Access is not null access function (X : Vector) return Real;
   --  Formula: (n + 1) n + (n + 1) + 3 n. Units: entries. Errors: none.
   function Work_Len (N : Natural) return Long_Long_Integer;
   --  Formula: minimize f by reflection, expansion, contraction and shrink
   --  of a simplex of n + 1 points; X holds the best vertex on return, also
   --  on Iteration_Limit. Initial steps: 0.05 max (abs x, 1). A trial value
   --  that is not finite counts as +inf. Units: X and absolute x tolerances
   --  in coordinate units; values and absolute f tolerances in objective
   --  units. Errors: Invalid_Input (x, options, work, in this order),
   --  Non_Finite_Value for a start value, Iteration_Limit at Max_Iter or
   --  Max_Evals.
   function Nelder_Mead
     (Objective : Objective_Access;
      X         : in out Vector;
      Options   : Types.Options_Type;
      Work      : Vector) return Fit_Result
   with Pre => X'First = 0 and then Work'First = 0;
   --  As Nelder_Mead, with trials clipped to Lower <= x <= Upper, and an
   --  initial step that turns inward when it passes Upper. Units: bounds in
   --  coordinate units. Errors: Invalid_Input (lower, upper, lower order,
   --  x inside bounds, then as above), Non_Finite_Value, Iteration_Limit.
   function Nelder_Mead_Bounded
     (Objective    : Objective_Access;
      X            : in out Vector;
      Lower, Upper : Vector;
      Options      : Types.Options_Type;
      Work         : Vector) return Fit_Result
   with
     Pre =>
       X'First = 0
       and then Work'First = 0
       and then Lower'First = 0
       and then Upper'First = 0;
end Ricemath_Optim_Small.Generic_Nelder_Mead;
