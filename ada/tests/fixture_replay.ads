with Fixture_Tables;
with Ricemath_Optim_Small;

generic
   type Real is digits <>;
package Fixture_Replay with SPARK_Mode => Off is
   --  Replay compares floating-point values with each fixture row's bound.
   package Types is new Ricemath_Optim_Small.Generic_Types (Real);
   type Vector is array (Positive range <>) of Real;
   type Outcome (Length : Natural) is record
      Values    : Vector (1 .. Length);
      Has_Error : Boolean := False;
      Error     : Types.Error_Type;
      Has_Evals : Boolean := False;
      Evals     : Ricemath_Optim_Small.Count := 0;
   end record;
   Replay_Error : exception;
   function Accepts (C : Fixture_Tables.Row; Got : Outcome) return Boolean;
   procedure Replay
     (Path, Name : String;
      Run        :
        not null access function (C : Fixture_Tables.Row) return Outcome);
end Fixture_Replay;
