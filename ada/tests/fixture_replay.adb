with Ricemath_Optim_Small.Generic_Floats;

package body Fixture_Replay is
   use Fixture_Tables;
   use Ricemath_Optim_Small;
   use Ada.Strings.Unbounded;
   package F is new Ricemath_Optim_Small.Generic_Floats (Real);
   procedure Fail (C : Row; R : in out Report; Why : String);
   procedure Fail (C : Row; R : in out Report; Why : String) is
   begin
      R.Failures := R.Failures + 1;
      Append
        (R.Diagnostics,
         "line" & Natural'Image (C.Line) & ": " & Why & ASCII.LF);
   end Fail;
   function Matches (Want : String; E : Types.Error_Type) return Boolean;
   function Matches (Want : String; E : Types.Error_Type) return Boolean is
   begin
      case E.Kind is
         when Invalid_Input         =>
            return Want = "InvalidInput:" & Types.Texts.To_String (E.Name);

         when Non_Finite_Value      =>
            return Want = "NonFiniteValue";

         when Iteration_Limit       =>
            return Want = "IterationLimit";

         when Not_Positive_Definite =>
            return Want = "NotPositiveDefinite";
      end case;
   end Matches;
   procedure Check_Value (C : Row; Got : Outcome; R : in out Report);
   procedure Check_Value (C : Row; Got : Outcome; R : in out Report) is
      Index : constant Natural := Natural'Value (Field (C, Index_Col));
      O     : constant Long_Float := Number (C, Oracle_Col);
      U     : constant Long_Float :=
        (if Field (C, Unit_Col) = "eps" then Long_Float (F.Epsilon) else 1.0);
      Scale : constant Long_Float := Number (C, Scale_Col);
      Bound : constant Long_Float := Number (C, K_Col) * U * Scale;
   begin
      if Index >= Got.Length then
         Fail (C, R, "missing value");
         return;
      end if;
      declare
         Y : constant Long_Float := Long_Float (Got.Values (Index + 1));
      begin
         R.Worst := Long_Float'Max (R.Worst, abs (Y - O) / (U * Scale));
         if Y /= Y or else abs (Y - O) > Bound then
            Fail (C, R, "route O");
         end if;
         if Field (C, X_Col) /= "-" then
            R.X_Rows := R.X_Rows + 1;
            if abs (Y - Number (C, X_Col))
              > Bound + abs (Number (C, X_Col) - O)
            then
               Fail (C, R, "route X");
            end if;
         end if;
      end;
      if Field (C, Evals_Col) /= "-" and then Got.Has_Evals then
         R.Eval_Rows := R.Eval_Rows + 1;
         declare
            E : constant Long_Float := Number (C, Evals_Col);
         begin
            if Long_Float (Got.Evals) > Long_Float'Max (2.0 * E, E + 30.0) then
               Fail (C, R, "route P");
            end if;
         end;
      end if;
   end Check_Value;
   procedure Check (C : Row; Got : Outcome; R : in out Report) is
   begin
      R.Rows := R.Rows + 1;
      if Field (C, Error_Col) /= "-" then
         R.Error_Rows := R.Error_Rows + 1;
         if not Got.Has_Error
           or else not Matches (Field (C, Error_Col), Got.Error)
         then
            Fail (C, R, "expected " & Field (C, Error_Col));
         end if;
      elsif Got.Has_Error then
         Fail (C, R, "unexpected error");
      else
         Check_Value (C, Got, R);
      end if;
   end Check;
   function Replay
     (Path, Name : String;
      Run        : not null access function (C : Row) return Outcome)
      return Report
   is
      Data : constant Table := Read (Path);
      R    : Report;
   begin
      for C of Data loop
         if Field (C, Function_Col) = Name then
            Check (C, Run (C), R);
         end if;
      end loop;
      if R.Rows = 0 or else R.Failures > 0 then
         raise Replay_Error
           with
             "failed rows: "
             & Path
             & " "
             & Name
             & (if R.Rows = 0
                then ": no rows"
                else ASCII.LF & To_String (R.Diagnostics));
      end if;
      return R;
   end Replay;
end Fixture_Replay;
