--  Cholesky routines use IEEE arithmetic outside SPARK.

generic
   type Real is digits <>;
   with package Types is new Generic_Types (Real);
package Ricemath_Optim_Small.Generic_Linalg with SPARK_Mode => Off is
   type Vector is array (Natural range <>) of Real;
   --  Row-major storage. Every vector starts at index 0.
   type Status (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Error : Types.Error_Type;
      end case;
   end record;
   --  Formula: A = L L^T. Units of L are the square root of units of A.
   --  Errors: Invalid_Input (n, a), then Not_Positive_Definite at the
   --  first pivot that is not greater than 0 (NaN too).
   procedure Cholesky_Factor
     (A : in out Vector; N : Natural; Result : out Status)
   with Pre => A'First = 0;
   --  Formula: solve L L^T x = b, b is replaced by x. Units: B / A.
   --  Errors: Invalid_Input (n, l, then b), checked before b changes.
   procedure Cholesky_Solve
     (L : Vector; N : Natural; B : in out Vector; Result : out Status)
   with Pre => L'First = 0 and then B'First = 0;
   --  Formula: 2 * sum ln (l_ii), dimensionless.
   --  Errors: Invalid_Input (n, l, pivots must be positive).
   function Cholesky_Logdet (L : Vector; N : Natural) return Types.Result
   with Pre => L'First = 0;
   --  Formula: Out_M = (L L^T)^-1, units are reciprocal units of A.
   --  Errors: Invalid_Input (n, l, pivots, then out), before any write.
   procedure Cholesky_Inverse
     (L : Vector; N : Natural; Out_M : in out Vector; Result : out Status)
   with Pre => L'First = 0 and then Out_M'First = 0;
   --  Formula: factor of L L^T + v v^T; v is overwritten. Units of factor.
   --  Errors: Invalid_Input (n, l, pivots, then v short or not finite).
   procedure Cholesky_Rank1_Update
     (L : in out Vector; N : Natural; V : in out Vector; Result : out Status)
   with Pre => L'First = 0 and then V'First = 0;
private
   --  Helpers of the body, declared here for the style check.
   function Check_Factor (L : Vector; N : Natural) return Status;
   procedure Solve
     (L : Vector; N : Natural; B : in out Vector; Base : Natural);
end Ricemath_Optim_Small.Generic_Linalg;
