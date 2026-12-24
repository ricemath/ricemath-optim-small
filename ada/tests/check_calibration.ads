with AUnit.Test_Fixtures;

package Check_Calibration
  with SPARK_Mode => Off
is
   --  Tests exercise floating-point arithmetic and fixture input.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   --  Replay of tests/data/calibration_curves.tsv with the bounds of the
   --  Rust tests, then one invalid input.
   procedure Long_Calibration (T : in out Fixture);
   procedure Float_Calibration (T : in out Fixture);
end Check_Calibration;
