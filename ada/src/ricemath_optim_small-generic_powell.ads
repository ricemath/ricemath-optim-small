--  Powell's method uses IEEE arithmetic outside SPARK.

generic
   type Real is digits <>;
   with package Types is new Generic_Types (Real);
package Ricemath_Optim_Small.Generic_Powell with SPARK_Mode => Off is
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
   --  Formula: n n + 3 n. Units: entries. Errors: none.
   function Work_Len (N : Natural) return Long_Long_Integer;
   --  Formula: minimize f by line searches (bracket, then Brent) along a
   --  set of n directions; the net move of each pass replaces one direction
   --  when 2 (fs - 2 fx + ft) (fs - fx - big)^2 < big (fs - ft)^2. Stops
   --  when 2 (fs - fx) <= ftol_rel (abs fs + abs fx) + ftol_abs. X holds the
   --  best point on return, also on Iteration_Limit. Units: X and absolute
   --  x tolerances in coordinate units; values and absolute f tolerances in
   --  objective units. Errors: Invalid_Input (x, options, work, in this
   --  order), Non_Finite_Value for a start value, Iteration_Limit at
   --  Max_Iter, at Max_Evals or when a line search fails.
   function Powell
     (Objective : Objective_Access;
      X         : in out Vector;
      Options   : Types.Options_Type;
      Work      : Vector) return Fit_Result
   with Pre => X'First = 0 and then Work'First = 0;
   --  As Powell, with every trial clipped to Lower <= x <= Upper and the
   --  line search run on the part of the line inside the box. Units: bounds
   --  in coordinate units. Errors: Invalid_Input (lower, upper, lower
   --  order, x inside the box, then as above), Non_Finite_Value,
   --  Iteration_Limit.
   function Powell_Bounded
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
end Ricemath_Optim_Small.Generic_Powell;
