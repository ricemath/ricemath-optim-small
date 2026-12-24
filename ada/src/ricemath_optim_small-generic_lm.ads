with Ricemath_Optim_Small.Generic_Linalg;

--  Levenberg-Marquardt uses IEEE arithmetic outside SPARK.

generic
   type Real is digits <>;
   with package Types is new Generic_Types (Real);
   with package L is new Generic_Linalg (Real, Types);
package Ricemath_Optim_Small.Generic_Lm with SPARK_Mode => Off is
   subtype Vector is L.Vector;
   type Fit_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Item : Types.Minimum_Type;

         when False =>
            Error : Types.Error_Type;
      end case;
   end record;
   --  Residual (X, R) writes the M residuals. Jacobian (X, J) writes the
   --  M by N Jacobian row by row. Every vector starts at index 0.
   type Residual_Access is
     not null access procedure (X : Vector; R : out Vector);
   type Jacobian_Access is
     not null access procedure (X : Vector; J : out Vector);
   --  Formula: m n + 2 m + 2 n n + 3 n. Units: entries. Errors: none.
   function Work_Len (M, N : Natural) return Long_Long_Integer;
   --  Formula: minimize F = 1/2 sum r_k^2 with a caller Jacobian; X holds
   --  the best point. Units: F is residual squared. Errors: Invalid_Input
   --  (x, m, options, work, in this order), Non_Finite_Value at the start,
   --  Iteration_Limit at Max_Iter or Max_Evals.
   function Levenberg_Marquardt
     (Residual : Residual_Access;
      Jacobian : Jacobian_Access;
      X        : in out Vector;
      M        : Natural;
      Options  : Types.Options_Type;
      Work     : Vector) return Fit_Result
   with Pre => X'First = 0 and then Work'First = 0;
   --  As Levenberg_Marquardt, with weights (1/s^2) that multiply the
   --  squared residuals: residuals and Jacobian rows are scaled by
   --  sqrt (weight). Weights start at index 0. Errors: as above, then
   --  Invalid_Input (weights).
   function Levenberg_Marquardt_Weighted
     (Residual : Residual_Access;
      Jacobian : Jacobian_Access;
      Weights  : Vector;
      X        : in out Vector;
      M        : Natural;
      Options  : Types.Options_Type;
      Work     : Vector) return Fit_Result
   with Pre => X'First = 0 and then Work'First = 0 and then Weights'First = 0;
   --  As Levenberg_Marquardt, with forward differences for the Jacobian.
   --  Each Jacobian adds N evaluations. Errors: as above.
   function Levenberg_Marquardt_FD
     (Residual : Residual_Access;
      X        : in out Vector;
      M        : Natural;
      Options  : Types.Options_Type;
      Work     : Vector) return Fit_Result
   with Pre => X'First = 0 and then Work'First = 0;
   --  Formula: Work_Len (M, N) + 2 M + N. Units: entries. Errors: none.
   function Robust_Work_Len (M, N : Natural) return Long_Long_Integer;
   --  Formula: minimize sum f_scale^2 rho ((r / f_scale)^2) / 2 by
   --  reweighted LM (weights rho'); Linear is plain LM. Loss kinds: Linear,
   --  Soft_L1, Huber, Cauchy, Arctan. Units: F_Scale is residual units.
   --  Errors: as Levenberg_Marquardt, work shorter than Robust_Work_Len,
   --  F_Scale not finite or not above 0 (Invalid_Input, checked in this
   --  order after x, m, options), Non_Finite_Value at the start,
   --  Iteration_Limit (robust cost, passes and evaluations).
   function Levenberg_Marquardt_Robust
     (Residual : Residual_Access;
      Jacobian : Jacobian_Access;
      Loss     : Loss_Kind;
      F_Scale  : Real;
      X        : in out Vector;
      M        : Natural;
      Options  : Types.Options_Type;
      Work     : Vector) return Fit_Result
   with Pre => X'First = 0 and then Work'First = 0;
end Ricemath_Optim_Small.Generic_Lm;
