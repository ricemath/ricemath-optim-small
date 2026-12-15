with Ricemath_Optim_Small.Generic_Floats;
with Ricemath_Optim_Small.Generic_Options;

package body Ricemath_Optim_Small.Generic_Bracket is
   package F is new Ricemath_Optim_Small.Generic_Floats (Real);
   package Opt is new Ricemath_Optim_Small.Generic_Options (Real, Types);
   function Value (V : Real) return Real
   is (if F.Is_Finite (V) then V else F.Infinity);
   function Bracket_Min
     (Objective : not null access function (X : Real) return Real;
      A, B      : Real;
      Options   : Types.Options_Type) return Bracket_Result
   is
      PHI64       : constant Long_Float := 1.618_033_988_749_895;
      Phi         : constant Real := Real (PHI64);
      Checked     : Types.Result;
      Lo, Mid, Hi : Real := 0.0;
      FA, FB, FC  : Real;
      Evals       : Count := 1;
      function Limit (X, V : Real) return Bracket_Result
      is (Ok    => False,
          Error => (Iteration_Limit, X, V, 0, Evals));
   begin
      if not F.Is_Finite (A) then
         return (Ok => False, Error => Types.Invalid ("a", "must be finite"));
      elsif not F.Is_Finite (B) then
         return (Ok => False, Error => Types.Invalid ("b", "must be finite"));
      elsif A = B then
         return
           (Ok    => False,
            Error => Types.Invalid ("b", "must differ from a"));
      end if;
      Checked := Opt.Validate (Options);
      if not Checked.Ok then
         return (Ok => False, Error => Checked.Error);
      end if;
      Lo := A;
      Mid := B;
      FA := Objective (Lo);
      if not F.Is_Finite (FA) then
         return
           (Ok    => False,
            Error => (Kind => Non_Finite_Value, NF_Evaluations => Evals));
      end if;
      FB := Value (Objective (Mid));
      Evals := 2;
      if FB > FA then
         declare
            T, TF : constant Real := Lo;
         begin
            Lo := Mid;
            Mid := T;
            FA := FB;
            FB := FA;
            pragma Unreferenced (TF);
         end;
      end if;
      Hi := Mid + Phi * (Mid - Lo);
      FC := Value (Objective (Hi));
      Evals := 3;
      while FC < FB loop
         if Evals >= Options.Max_Evals then
            return Limit (Hi, FC);
         end if;
         Lo := Mid;
         FA := FB;
         Mid := Hi;
         FB := FC;
         Hi := Mid + Phi * (Mid - Lo);
         if not F.Is_Finite (Hi) then
            return Limit (Mid, FB);
         end if;
         FC := Value (Objective (Hi));
         Evals := Evals + 1;
      end loop;
      return (Ok => True, Item => (Lo, Mid, Hi, FA, FB, FC, Evals));
   end Bracket_Min;
end Ricemath_Optim_Small.Generic_Bracket;
