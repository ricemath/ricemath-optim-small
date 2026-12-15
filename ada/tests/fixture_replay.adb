with Ricemath_Optim_Small.Generic_Floats;

package body Fixture_Replay is
   use Fixture_Tables;
   use Ricemath_Optim_Small;
   package F is new Ricemath_Optim_Small.Generic_Floats (Real);
   function Accepts (C : Row; Got : Outcome) return Boolean is
      Want : constant String := Field (C, Error_Col);
   begin
      if Want /= "-" then
         if not Got.Has_Error then
            return False;
         end if;
         case Got.Error.Kind is
            when Invalid_Input         =>
               return
                 Want
                 = "InvalidInput:" & Types.Texts.To_String (Got.Error.Name);

            when Non_Finite_Value      =>
               return Want = "NonFiniteValue";

            when Iteration_Limit       =>
               return Want = "IterationLimit";

            when Not_Positive_Definite =>
               return Want = "NotPositiveDefinite";
         end case;
      elsif Got.Has_Error then
         return False;
      end if;
      declare
         I     : constant Natural := Natural'Value (Field (C, Index_Col));
         O     : constant Long_Float := Number (C, Oracle_Col);
         U     : constant Long_Float :=
           (if Field (C, Unit_Col) = "eps"
            then Long_Float (F.Epsilon)
            else 1.0);
         Bound : constant Long_Float :=
           Number (C, K_Col) * U * Number (C, Scale_Col);
      begin
         if I >= Got.Length then
            return False;
         end if;
         declare
            Y : constant Long_Float := Long_Float (Got.Values (I + 1));
         begin
            if not (abs (Y - O) <= Bound) then
               return False;
            elsif Field (C, X_Col) /= "-"
              and then not (abs (Y - Number (C, X_Col))
                            <= Bound + abs (Number (C, X_Col) - O))
            then
               return False;
            end if;
         end;
      end;
      return
        Field (C, Evals_Col) = "-"
        or else not Got.Has_Evals
        or else Long_Float (Got.Evals)
                <= Long_Float'Max
                     (2.0 * Number (C, Evals_Col),
                      Number (C, Evals_Col) + 30.0);
   end Accepts;
   procedure Replay
     (Path, Name : String;
      Run        : not null access function (C : Row) return Outcome)
   is
      Count : Natural := 0;
   begin
      for C of Read (Path) loop
         if Field (C, Function_Col) = Name then
            Count := Count + 1;
            if not Accepts (C, Run (C)) then
               raise Replay_Error
                 with Path & ": line" & Natural'Image (C.Line);
            end if;
         end if;
      end loop;
      if Count = 0 then
         raise Replay_Error with Path & ": no rows for " & Name;
      end if;
   end Replay;
end Fixture_Replay;
