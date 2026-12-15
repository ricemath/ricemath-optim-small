--  Covariance routines use IEEE arithmetic outside SPARK.

generic
   type Real is digits <>;
   with package Types is new Generic_Types (Real);
   with package Linalg is new Generic_Linalg (Real, Types);
package Ricemath_Optim_Small.Generic_Covariance with SPARK_Mode => Off is
   --  Formula: s^2 (J^T J)^-1, s^2 = 2 cost / (m - n). J is m by n,
   --  row-major. Units: parameter i times parameter j.
   --  Errors: Invalid_Input (n, m, jac, cost, cov, work), then
   --  Not_Positive_Definite at the first failed pivot.
   procedure Covariance
     (Jac    : Linalg.Vector;
      M, N   : Natural;
      Cost   : Real;
      Cov    : in out Linalg.Vector;
      Work   : in out Linalg.Vector;
      Result : out Linalg.Status)
   with Pre => Jac'First = 0 and then Cov'First = 0 and then Work'First = 0;
   --  Formula: (J^T J)^-1, that is s^2 = 1. The units are as in Covariance.
   --  Errors: as Covariance, with no cost check and m >= n.
   procedure Covariance_Unscaled
     (Jac    : Linalg.Vector;
      M, N   : Natural;
      Cov    : in out Linalg.Vector;
      Work   : in out Linalg.Vector;
      Result : out Linalg.Status)
   with Pre => Jac'First = 0 and then Cov'First = 0 and then Work'First = 0;
   --  Formula: se_i = sqrt (cov_ii). Units of each parameter.
   --  Errors: Invalid_Input (n, cov, se, then a negative or not finite
   --  diagonal as cov). SE is unchanged on error.
   procedure Standard_Errors
     (Cov    : Linalg.Vector;
      N      : Natural;
      SE     : in out Linalg.Vector;
      Result : out Linalg.Status)
   with Pre => Cov'First = 0 and then SE'First = 0;
   --  Formula: cov_ij / sqrt (cov_ii cov_jj), diagonal 1, no units.
   --  Errors: Invalid_Input (n, cov, corr, then a diagonal that is not
   --  finite and positive as cov). Corr is unchanged on error.
   procedure Correlation
     (Cov    : Linalg.Vector;
      N      : Natural;
      Corr   : in out Linalg.Vector;
      Result : out Linalg.Status)
   with Pre => Cov'First = 0 and then Corr'First = 0;
end Ricemath_Optim_Small.Generic_Covariance;
