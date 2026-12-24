with Ricemath_Optim_Small.Generic_Linalg;

--  Covariance of fitted parameters uses IEEE arithmetic outside SPARK.

generic
   type Real is digits <>;
   with package Types is new Generic_Types (Real);
   with package L is new Generic_Linalg (Real, Types);
package Ricemath_Optim_Small.Generic_Covariance with SPARK_Mode => Off is
   --  Formula: Cov = s^2 (J^T J)^-1 with s^2 = 2 Cost / (M - N). Jac is
   --  row-major M by N (index 0), Cov receives N by N, Work holds N N + N
   --  entries. Units: parameter i times parameter j. Errors: Invalid_Input
   --  (n, m, jac, cost, cov, work, in this order, before any write), then
   --  Not_Positive_Definite at the failed pivot of J^T J.
   procedure Covariance
     (Jac    : L.Vector;
      M, N   : Natural;
      Cost   : Real;
      Cov    : in out L.Vector;
      Work   : L.Vector;
      Result : out L.Status)
   with Pre => Jac'First = 0 and then Cov'First = 0 and then Work'First = 0;
   --  Formula: (J^T J)^-1, the covariance with s^2 = 1. Same arguments,
   --  units and errors as Covariance, without Cost.
   procedure Covariance_Unscaled
     (Jac    : L.Vector;
      M, N   : Natural;
      Cov    : in out L.Vector;
      Work   : L.Vector;
      Result : out L.Status)
   with Pre => Jac'First = 0 and then Cov'First = 0 and then Work'First = 0;
   --  Formula: se_i = sqrt (cov_ii). Cov is N by N row-major, Se receives N
   --  values. Units: those of the parameter. Errors: Invalid_Input (cov
   --  length, se length, then cov diagonal not finite or negative), before
   --  any write.
   procedure Standard_Errors
     (Cov    : L.Vector;
      N      : Natural;
      Se     : in out L.Vector;
      Result : out L.Status)
   with Pre => Cov'First = 0 and then Se'First = 0;
   --  Formula: corr_ij = cov_ij / sqrt (cov_ii cov_jj), diagonal 1. Cov is
   --  N by N, Corr receives N N values. Unitless. Errors: Invalid_Input
   --  (cov, corr, then cov diagonal not finite or not positive), before any
   --  write.
   procedure Correlation
     (Cov    : L.Vector;
      N      : Natural;
      Corr   : in out L.Vector;
      Result : out L.Status)
   with Pre => Cov'First = 0 and then Corr'First = 0;
end Ricemath_Optim_Small.Generic_Covariance;
