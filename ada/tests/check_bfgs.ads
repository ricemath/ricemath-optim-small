with AUnit.Test_Fixtures;

package Check_Bfgs
  with SPARK_Mode => Off
is
   --  Tests exercise floating-point arithmetic and fixture input.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   --  Replay of tests/data/bfgs.tsv with the bounds of the Rust tests, the
   --  difference gradient, a function without a lower limit and invalid
   --  input (Long_Float).
   procedure Long_Bfgs (T : in out Fixture);
   --  The quadratic with n = 4 and the invalid input (Float).
   procedure Float_Bfgs (T : in out Fixture);
end Check_Bfgs;
