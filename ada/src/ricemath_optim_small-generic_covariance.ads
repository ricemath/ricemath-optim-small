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
      Work   : in out L.Vector;
      Result : out L.Status)
   with Pre => Jac'First = 0 and then Cov'First = 0 and then Work'First = 0;
end Ricemath_Optim_Small.Generic_Covariance;
