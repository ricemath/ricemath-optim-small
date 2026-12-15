with Ada.Strings.Bounded;

--  Ricemath_Optim_Small: root package of the crate.
--  Types without float arithmetic: SPARK_Mode On.

package Ricemath_Optim_Small
  with SPARK_Mode => On
is
   Version           : constant String := "0.1.1";
   type Count is mod 2**32;
   --  A count of iterations or evaluations (u32 in the Rust crate).
   Default_Max_Iter  : constant Count := 10_000;
   Default_Max_Evals : constant Count := 100_000;
   type Error_Kind is
     (Invalid_Input, Non_Finite_Value, Iteration_Limit, Not_Positive_Definite);
   --  One kind for each variant of the Rust Error enum.
   type Stop_Kind is (Tolerance, Gradient, Small_Step, No_Progress);
   type Loss_Kind is (Linear, Soft_L1, Huber, Cauchy, Arctan);
   --  Float defaults need elementary functions outside SPARK.
   generic
      type Real is digits <>;
   package Generic_Types with SPARK_Mode => Off is
      package Texts is new
        Ada.Strings.Bounded.Generic_Bounded_Length (Max => 64);
      --  Bounded text for the name and the reason of an invalid input.
      type Error_Type (Kind : Error_Kind := Invalid_Input) is record
         case Kind is
            when Invalid_Input =>
               Name   : Texts.Bounded_String;
               Reason : Texts.Bounded_String;

            when Non_Finite_Value =>
               NF_Evaluations : Count;

            when Iteration_Limit =>
               X, Value                      : Real;
               IL_Iterations, IL_Evaluations : Count;

            when Not_Positive_Definite =>
               Column : Natural;
         end case;
      end record;
      function Invalid (Name, Reason : String) return Error_Type;
      function Message (E : Error_Type) return String;
      --  The text of the Rust Display of the error.
      type Result (Ok : Boolean := True) is record
         case Ok is
            when True =>
               Value : Real;

            when False =>
               Error : Error_Type;
         end case;
      end record;
      type Scalar_Type is record
         X, Value                : Real;
         Low, High               : Real;
         Iterations, Evaluations : Count;
         Stop                    : Stop_Kind;
      end record;
      type Bracket_Type is record
         A, B, C     : Real;
         FA, FB, FC  : Real;
         Evaluations : Count;
      end record;
      type Minimum_Type is record
         Value                   : Real;
         Iterations, Evaluations : Count;
         Jacobians               : Count;
         Stop                    : Stop_Kind;
      end record;
      type Options_Type is record
         Xtol_Abs, Xtol_Rel, Ftol_Abs, Ftol_Rel : Real;
         Gtol                                   : Real;
         Max_Iter                               : Count;
         Max_Evals                              : Count;
      end record;
      function Default_Options return Options_Type;
      --  Same values as the Rust Default of Options.
      function Image (V : Real) return String;
      --  The shortest text that reads back to V, as Rust prints it.
   end Generic_Types;
end Ricemath_Optim_Small;
