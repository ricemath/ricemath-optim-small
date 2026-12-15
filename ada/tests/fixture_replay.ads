with Ada.Strings.Unbounded;
with Fixture_Tables;
with Ricemath_Optim_Small;

generic
   type Real is digits <>;
package Fixture_Replay with SPARK_Mode => Off is
   --  Replay compares floating-point values and reports test diagnostics.
   package Types is new Ricemath_Optim_Small.Generic_Types (Real);
   type Vector is array (Natural range <>) of Real;
   type Outcome (Length : Natural := 0) is record
      Values    : Vector (0 .. Length - 1);
      Has_Error : Boolean := False;
      Error     : Types.Error_Type;
      Has_Evals : Boolean := False;
      Evals     : Ricemath_Optim_Small.Count := 0;
   end record;
   type Report is record
      Rows, Error_Rows, X_Rows, Eval_Rows, Failures : Natural := 0;
      Worst                                         : Long_Float := 0.0;
      Diagnostics                                   :
        Ada.Strings.Unbounded.Unbounded_String;
   end record;
   Replay_Error : exception;
   --  Check uses the row's O/X bounds and P ceiling in Long_Float arithmetic.
   procedure Check (C : Fixture_Tables.Row; Got : Outcome; R : in out Report);
   function Replay
     (Path, Name : String;
      Run        :
        not null access function (C : Fixture_Tables.Row) return Outcome)
      return Report;
end Fixture_Replay;
