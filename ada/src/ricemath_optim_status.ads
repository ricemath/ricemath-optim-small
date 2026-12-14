with Interfaces.C;

--  Shared tags and counts have no floating-point operations.

package Ricemath_Optim_Status
  with SPARK_Mode => On
is
   Version : constant String := "0.1.1";
   type Error_Kind is
     (Invalid_Input, Non_Finite_Value, Iteration_Limit, Not_Positive_Definite);
   type Stop is (Tolerance, Gradient, Small_Step, No_Progress);
   subtype Index is Interfaces.C.size_t;
   type Count is mod 2**32;
end Ricemath_Optim_Status;
