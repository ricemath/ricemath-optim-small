--  Ricemath_Optim_Small: root package of the crate.
--  Types without float arithmetic: SPARK_Mode On.

package Ricemath_Optim_Small
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.1";

   type Count is mod 2**32;
   --  A count of iterations or evaluations (u32 in the Rust crate).

   Default_Max_Iter  : constant Count := 10_000;
   Default_Max_Evals : constant Count := 100_000;

   type Error_Kind is
     (Invalid_Input,
      Non_Finite_Value,
      Iteration_Limit,
      Not_Positive_Definite);
   --  One kind for each variant of the Rust Error enum.

   type Stop_Kind is (Tolerance, Gradient, Small_Step, No_Progress);

   type Loss_Kind is (Linear, Soft_L1, Huber, Cauchy, Arctan);

end Ricemath_Optim_Small;
