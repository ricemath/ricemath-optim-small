--  BFGS and L-BFGS use IEEE arithmetic outside SPARK.

generic
   type Real is digits <>;
   with package Types is new Generic_Types (Real);
package Ricemath_Optim_Small.Generic_Bfgs with SPARK_Mode => Off is
   type Vector is array (Natural range <>) of Real;
   type Fit_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Item : Types.Minimum_Type;

         when False =>
            Error : Types.Error_Type;
      end case;
   end record;
   --  Objective (X, G, Value) writes the gradient into G and the value into
   --  Value (indexes from 0).
   type Gradient_Access is
     not null access procedure
       (X : Vector; G : in out Vector; Value : out Real);
   type Objective_Access is not null access function (X : Vector) return Real;
   --  Formula: n n + 7 n. Units: entries. Errors: none.
   function Bfgs_Work_Len (N : Natural) return Long_Long_Integer;
   --  Formula: n n + 8 n. Units: entries. Errors: none.
   function Bfgs_Fd_Work_Len (N : Natural) return Long_Long_Integer;
   --  Formula: 2 m n + 2 m + 6 n. Units: entries. Errors: none.
   function Lbfgs_Work_Len
     (N : Natural; History : Natural) return Long_Long_Integer;
   --  Formula: BFGS quasi-Newton minimization with a strong Wolfe line
   --  search. Stops when max |g| <= Gtol, or when the value change and the
   --  step are below the tolerances. X holds the best point on return, also
   --  on Iteration_Limit. Work holds an estimate of the inverse Hessian in
   --  its first n n entries on return (row by row). Units: X in coordinate
   --  units, values in objective units. Result: Jacobians counts gradient
   --  calls. Errors: Invalid_Input (x, options, work, in this order),
   --  Non_Finite_Value for the start, Iteration_Limit.
   function Bfgs
     (Objective : Gradient_Access;
      X         : in out Vector;
      Options   : Types.Options_Type;
      Work      : in out Vector) return Fit_Result
   with Pre => X'First = 0 and then Work'First = 0;
   --  As Bfgs with a central-difference gradient; Evaluations is Jacobians
   --  (2 n + 1). Errors: as Bfgs.
   function Bfgs_Fd
     (Objective : Objective_Access;
      X         : in out Vector;
      Options   : Types.Options_Type;
      Work      : in out Vector) return Fit_Result
   with Pre => X'First = 0 and then Work'First = 0;
   --  As Bfgs, with the last History pairs (History at least 1). Errors:
   --  Invalid_Input (x, options, history, work), as Bfgs.
   function Lbfgs
     (Objective : Gradient_Access;
      X         : in out Vector;
      History   : Natural;
      Options   : Types.Options_Type;
      Work      : in out Vector) return Fit_Result
   with Pre => X'First = 0 and then Work'First = 0;
end Ricemath_Optim_Small.Generic_Bfgs;
