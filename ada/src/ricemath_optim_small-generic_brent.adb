with Ricemath_Optim_Small.Generic_Floats;
with Ricemath_Optim_Small.Generic_Options;

package body Ricemath_Optim_Small.Generic_Brent is
   package F is new Ricemath_Optim_Small.Generic_Floats (Real);
   package Opt is new Ricemath_Optim_Small.Generic_Options (Real, Types);
   C_Golden : constant Long_Float := 0.381_966_011_250_105_1;
   Golden   : constant Real := Real (C_Golden);

   function Value (V : Real) return Real
   is (if F.Is_Finite (V) then V else F.Infinity);

   type Search is record
      Lo, Hi, X, W, V, Fx, Fw, Fv, D, E : Real := 0.0;
   end record;

   --  The next trial point; updates the steps D and E.
   procedure Trial (S : in out Search; Mid, T1, T2 : Real; U : out Real);
   procedure Trial (S : in out Search; Mid, T1, T2 : Real; U : out Real) is
      Parabolic : Boolean := False;
      R, Q, P   : Real;
   begin
      if F.Absolute (S.E) > T1 then
         R := (S.X - S.W) * (S.Fx - S.Fv);
         Q := (S.X - S.V) * (S.Fx - S.Fw);
         P := (S.X - S.V) * Q - (S.X - S.W) * R;
         Q := F.Two * (Q - R);
         if Q > F.Zero then
            P := -P;
         else
            Q := -Q;
         end if;
         if F.Absolute (P) < F.Absolute (F.Half * Q * S.E)
           and then P > Q * (S.Lo - S.X)
           and then P < Q * (S.Hi - S.X)
         then
            S.E := S.D;
            S.D := P / Q;
            if S.X + S.D - S.Lo < T2 or else S.Hi - (S.X + S.D) < T2 then
               S.D := (if S.X < Mid then T1 else -T1);
            end if;
            Parabolic := True;
         end if;
      end if;
      if not Parabolic then
         S.E := (if S.X < Mid then S.Hi - S.X else S.Lo - S.X);
         S.D := Golden * S.E;
      end if;
      if F.Absolute (S.D) >= T1 then
         U := S.X + S.D;
      elsif S.D > F.Zero then
         U := S.X + T1;
      else
         U := S.X - T1;
      end if;
   end Trial;

   --  Shrink the interval and move the three best points.
   procedure Update (S : in out Search; U, Fu : Real);
   procedure Update (S : in out Search; U, Fu : Real) is
   begin
      if Fu <= S.Fx then
         if U < S.X then
            S.Hi := S.X;
         else
            S.Lo := S.X;
         end if;
         S.V := S.W;
         S.Fv := S.Fw;
         S.W := S.X;
         S.Fw := S.Fx;
         S.X := U;
         S.Fx := Fu;
      else
         if U < S.X then
            S.Lo := U;
         else
            S.Hi := U;
         end if;
         if Fu <= S.Fw or else S.W = S.X then
            S.V := S.W;
            S.Fv := S.Fw;
            S.W := U;
            S.Fw := Fu;
         elsif Fu <= S.Fv or else S.V = S.X or else S.V = S.W then
            S.V := U;
            S.Fv := Fu;
         end if;
      end if;
   end Update;

   function Brent_Min
     (Objective : not null access function (X : Real) return Real;
      A, B      : Real;
      Options   : Types.Options_Type) return Scalar_Result
   is
      Checked : Types.Result;
      S       : Search;
      Evals   : Count := 1;
      Iters   : Count := 0;
      Fx0     : Real;
      Mid, T1 : Real;
      U       : Real;
   begin
      if not F.Is_Finite (A) then
         return (Ok => False, Error => Types.Invalid ("a", "must be finite"));
      elsif not F.Is_Finite (B) then
         return (Ok => False, Error => Types.Invalid ("b", "must be finite"));
      elsif A = B then
         return
           (Ok => False, Error => Types.Invalid ("b", "must differ from a"));
      end if;
      Checked := Opt.Validate (Options);
      if not Checked.Ok then
         return (Ok => False, Error => Checked.Error);
      end if;
      S.Lo := F.Min (A, B);
      S.Hi := F.Max (A, B);
      S.X := S.Lo + Golden * (S.Hi - S.Lo);
      Fx0 := Objective (S.X);
      if not F.Is_Finite (Fx0) then
         return
           (Ok    => False,
            Error => (Kind => Non_Finite_Value, NF_Evaluations => 1));
      end if;
      S.W := S.X;
      S.V := S.X;
      S.Fx := Fx0;
      S.Fw := Fx0;
      S.Fv := Fx0;
      loop
         Mid := F.Half * (S.Lo + S.Hi);
         T1 := Options.Xtol_Abs + Options.Xtol_Rel * F.Absolute (S.X);
         if F.Absolute (S.X - Mid) <= F.Two * T1 - F.Half * (S.Hi - S.Lo) then
            return
              (Ok   => True,
               Item =>
                 (X           => S.X,
                  Value       => S.Fx,
                  Low         => S.Lo,
                  High        => S.Hi,
                  Iterations  => Iters,
                  Evaluations => Evals,
                  Stop        => Tolerance));
         end if;
         if Iters >= Options.Max_Iter or else Evals >= Options.Max_Evals then
            return
              (Ok    => False,
               Error => (Iteration_Limit, S.X, S.Fx, Iters, Evals));
         end if;
         Iters := Iters + 1;
         Trial (S, Mid, T1, F.Two * T1, U);
         Update (S, U, Value (Objective (U)));
         Evals := Evals + 1;
      end loop;
   end Brent_Min;
end Ricemath_Optim_Small.Generic_Brent;
