with AUnit.Test_Fixtures;

package Check_Nnls
  with SPARK_Mode => Off
is
   --  Tests exercise floating-point arithmetic and fixture input.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   --  Replay of tests/data/nnls.tsv with the bounds of the Rust tests, small
   --  cases and invalid input (Long_Float).
   procedure Long_Nnls (T : in out Fixture);
   --  Small cases and invalid input (Float).
   procedure Float_Nnls (T : in out Fixture);
end Check_Nnls;
