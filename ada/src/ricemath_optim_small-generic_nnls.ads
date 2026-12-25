with Ricemath_Optim_Small.Generic_Linalg;

--  Least squares with non-negative or bounded unknowns (active set method).
--  A is M by N, row-major, in units of B per unit of X. 1 <= N <= 64. All
--  vectors start at index 0. The work vector holds Nnls_Work_Len (M, N)
--  entries; on return its first N entries are the dual vector
--  W = A^T (B - A X).

generic
   type Real is digits <>;
   with package Types is new Generic_Types (Real);
   with package L is new Generic_Linalg (Real, Types);
package Ricemath_Optim_Small.Generic_Nnls with SPARK_Mode => Off is
   Max_N : constant := 64;
   type Outcome (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Residual_Norm : Real;
            Iterations    : Count;
            Free_Count    : Natural;

         when False =>
            Error : Types.Error_Type;
      end case;
   end record;
   --  Residual norm in the units of B, the number of outer passes and the
   --  number of unknowns that are not held at a bound, or the error.
   function Nnls_Work_Len (M, N : Natural) return Long_Long_Integer;
   --  Gives M * N + 2 * M + 4 * N.
   --  Solves min |A x - b| with x >= 0. Errors: Invalid_Input for M = 0,
   --  N outside 1 .. 64, a short vector, a value that is not finite or
   --  dependent free columns; Iteration_Limit after 3 N passes.
   function Nnls
     (A    : L.Vector;
      M, N : Natural;
      B    : L.Vector;
      X    : in out L.Vector;
      Work : in out L.Vector) return Outcome
   with
     Pre =>
       A'First = 0
       and then B'First = 0
       and then X'First = 0
       and then Work'First = 0;
   --  Row I is divided by Sigma (I), which has the units of B and is finite
   --  and above 0. Other rules as for Nnls.
   function Nnls_Weighted
     (A     : L.Vector;
      M, N  : Natural;
      B     : L.Vector;
      Sigma : L.Vector;
      X     : in out L.Vector;
      Work  : in out L.Vector) return Outcome
   with
     Pre =>
       A'First = 0
       and then B'First = 0
       and then Sigma'First = 0
       and then X'First = 0
       and then Work'First = 0;
   --  Lower (J) <= X (J) <= Upper (J); a bound may be infinite. The limit
   --  is 3 N + 10 passes. Invalid_Input named lower for NaN or lower > upper.
   function Bounded_Least_Squares
     (A            : L.Vector;
      M, N         : Natural;
      B            : L.Vector;
      Lower, Upper : L.Vector;
      X            : in out L.Vector;
      Work         : in out L.Vector) return Outcome
   with
     Pre =>
       A'First = 0
       and then B'First = 0
       and then Lower'First = 0
       and then Upper'First = 0
       and then X'First = 0
       and then Work'First = 0;
   --  Covariance N by N of the free unknowns (X (J) > 0) for the fixed
   --  free set, in Cov; the rows of unknowns at 0 are 0. Work holds 2 N N
   --  entries. Errors: Invalid_Input, Not_Positive_Definite.
   procedure Nnls_Covariance
     (A             : L.Vector;
      M, N          : Natural;
      X             : L.Vector;
      Residual_Norm : Real;
      Cov           : in out L.Vector;
      Work          : in out L.Vector;
      Result        : out L.Status)
   with
     Pre =>
       A'First = 0
       and then X'First = 0
       and then Cov'First = 0
       and then Work'First = 0;
   --  Nnls with the extra condition sum (X) = Total (0 or more, units of X),
   --  by one row of weight 1e6 |A|. Work holds Nnls_Work_Len (M + 1, N).
   function Nnls_With_Sum_Constraint
     (A     : L.Vector;
      M, N  : Natural;
      B     : L.Vector;
      Total : Real;
      X     : in out L.Vector;
      Work  : in out L.Vector) return Outcome
   with
     Pre =>
       A'First = 0
       and then B'First = 0
       and then X'First = 0
       and then Work'First = 0;
end Ricemath_Optim_Small.Generic_Nnls;
