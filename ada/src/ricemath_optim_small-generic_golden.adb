with Ricemath_Optim_Small.Generic_Floats;

package body Ricemath_Optim_Small.Generic_Golden is
   package F is new Ricemath_Optim_Small.Generic_Floats (Real);
   function Value (V : Real) return Real
   is (if F.Is_Finite (V) then V else F.Infinity);
   function Check_Inputs
     (A, B : Real; O : Types.Options_Type) return Types.Result;
   function Check_Inputs
     (A, B : Real; O : Types.Options_Type) return Types.Result
   is
      type Field is (Xtol_Abs, Xtol_Rel, Ftol_Abs, Ftol_Rel, Gtol);
      Values : constant array (Field) of Real :=
        [O.Xtol_Abs, O.Xtol_Rel, O.Ftol_Abs, O.Ftol_Rel, O.Gtol];
      function Name (I : Field) return String
      is (case I is
            when Xtol_Abs => "xtol_abs",
            when Xtol_Rel => "xtol_rel",
            when Ftol_Abs => "ftol_abs",
            when Ftol_Rel => "ftol_rel",
            when Gtol     => "gtol");
      function Bad (Name, Reason : String) return Types.Result
      is (Ok => False, Error => Types.Invalid (Name, Reason));
   begin
      if not F.Is_Finite (A) then
         return Bad ("a", "must be finite");
      elsif not F.Is_Finite (B) then
         return Bad ("b", "must be finite");
      elsif A = B then
         return Bad ("b", "must differ from a");
      end if;
      for I in Field loop
         if not (F.Is_Finite (Values (I)) and then Values (I) >= 0.0) then
            return Bad (Name (I), "must be finite and at least 0");
         end if;
      end loop;
      if O.Max_Iter = 0 then
         return Bad ("max_iter", "must be at least 1");
      elsif O.Max_Evals = 0 then
         return Bad ("max_evals", "must be at least 1");
      end if;
      return (Ok => True, Value => 0.0);
   end Check_Inputs;
   function Golden
     (Objective : not null access function (X : Real) return Real;
      A, B      : Real;
      Options   : Types.Options_Type) return Scalar_Result
   is
      Checked                : constant Types.Result :=
        Check_Inputs (A, B, Options);
      C64                    : constant Long_Float := 0.381_966_011_250_105_1;
      G                      : constant Real := Real (C64);
      Lo, Hi, X1, X2, F1, F2 : Real;
      S                      : Types.Scalar_Type;
   begin
      if not Checked.Ok then
         return (Ok => False, Error => Checked.Error);
      end if;
      Lo := Real'Min (A, B);
      Hi := Real'Max (A, B);
      X1 := Lo + G * (Hi - Lo);
      X2 := Hi - G * (Hi - Lo);
      F1 := Objective (X1);
      F2 := Objective (X2);
      if not F.Is_Finite (F1) and then not F.Is_Finite (F2) then
         return
           (Ok    => False,
            Error => (Kind => Non_Finite_Value, NF_Evaluations => 2));
      end if;
      F1 := Value (F1);
      F2 := Value (F2);
      S := (X2, F2, Lo, Hi, 0, 2, Tolerance);
      loop
         S.X := (if F1 <= F2 then X1 else X2);
         S.Value := (if F1 <= F2 then F1 else F2);
         exit when
           Hi - Lo <= 2.0 * (Options.Xtol_Abs + Options.Xtol_Rel * abs S.X);
         if S.Iterations >= Options.Max_Iter
           or else S.Evaluations >= Options.Max_Evals
         then
            return
              (Ok    => False,
               Error =>
                 (Iteration_Limit, S.X, S.Value, S.Iterations, S.Evaluations));
         end if;
         S.Iterations := S.Iterations + 1;
         if F1 <= F2 then
            Hi := X2;
            X2 := X1;
            F2 := F1;
            X1 := Lo + G * (Hi - Lo);
            if X1 >= X2 then
               S.X := X2;
               S.Value := F2;
               S.Stop := No_Progress;
               exit;
            end if;
            F1 := Value (Objective (X1));
         else
            Lo := X1;
            X1 := X2;
            F1 := F2;
            X2 := Hi - G * (Hi - Lo);
            if X2 <= X1 then
               S.X := X1;
               S.Value := F1;
               S.Stop := No_Progress;
               exit;
            end if;
            F2 := Value (Objective (X2));
         end if;
         S.Evaluations := S.Evaluations + 1;
      end loop;
      S.Low := Lo;
      S.High := Hi;
      return (Ok => True, Item => S);
   end Golden;
end Ricemath_Optim_Small.Generic_Golden;
