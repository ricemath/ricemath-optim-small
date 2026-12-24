with Ricemath_Optim_Small.Generic_Floats;

package body Ricemath_Optim_Small.Generic_Diff is
   package Fl is new Ricemath_Optim_Small.Generic_Floats (Real);
   function Bad_Eval (Name, Reason : String) return Eval_Result
   is (Ok => False, Error => Types.Invalid (Name, Reason));
   function Nonfinite (N : Count) return Types.Error_Type
   is (Kind => Non_Finite_Value, NF_Evaluations => N);
   function X_Ok (X : L.Vector) return Boolean;
   function X_Ok (X : L.Vector) return Boolean is
   begin
      if X'Length = 0 then
         return False;
      end if;
      for V of X loop
         if not Fl.Is_Finite (V) then
            return False;
         end if;
      end loop;
      return True;
   end X_Ok;
   function Bad_X return Eval_Result
   is (Bad_Eval ("x", "must be nonempty and finite"));
   function Gradient_FD
     (F : Objective_Access; X : in out L.Vector; G : in out L.Vector)
      return Eval_Result
   is
      N     : constant Natural := X'Length;
      H0    : constant Real := Fl.Cbrt (Fl.Epsilon);
      Evals : Count := 0;
   begin
      if not X_Ok (X) then
         return Bad_X;
      elsif G'Length < N then
         return Bad_Eval ("g", "must hold at least x.len() entries");
      end if;
      for J in 0 .. N - 1 loop
         declare
            Xj             : constant Real := X (J);
            H              : Real := H0 * abs Xj;
            Xp, Xm, Fp, Fm : Real;
         begin
            if H = Fl.Zero then
               H := H0;
            end if;
            Xp := Xj + H;
            Xm := Xj - H;
            X (J) := Xp;
            Fp := F (X);
            X (J) := Xm;
            Fm := F (X);
            X (J) := Xj;
            Evals := Evals + 2;
            if not Fl.Is_Finite (Fp) or else not Fl.Is_Finite (Fm) then
               return (Ok => False, Error => Nonfinite (Evals));
            end if;
            G (J) := (Fp - Fm) / (Xp - Xm);
         end;
      end loop;
      return (Ok => True, Evaluations => Evals);
   end Gradient_FD;
   --  One Richardson estimate at coordinate J (or the whole of X when F is
   --  the scalar rule), shared by the gradient and the derivative.
   function Gradient_Richardson
     (F : Objective_Access; X : in out L.Vector; G : in out L.Vector)
      return Eval_Result
   is
      N     : constant Natural := X'Length;
      H0    : constant Real := Fl.Sqrt (Fl.Cbrt (Fl.Epsilon));
      Evals : Count := 0;
   begin
      if not X_Ok (X) then
         return Bad_X;
      elsif G'Length < N then
         return Bad_Eval ("g", "must hold at least x.len() entries");
      end if;
      for J in 0 .. N - 1 loop
         declare
            Xj  : constant Real := X (J);
            H   : Real := H0 * abs Xj;
            D   : array (1 .. 2) of Real;
            Div : Real := Fl.One;
         begin
            if H = Fl.Zero then
               H := H0;
            end if;
            for I in 1 .. 2 loop
               declare
                  Step   : constant Real := H / Div;
                  Xp     : constant Real := Xj + Step;
                  Xm     : constant Real := Xj - Step;
                  Fp, Fm : Real;
               begin
                  X (J) := Xp;
                  Fp := F (X);
                  X (J) := Xm;
                  Fm := F (X);
                  X (J) := Xj;
                  Evals := Evals + 2;
                  if not Fl.Is_Finite (Fp) or else not Fl.Is_Finite (Fm) then
                     return (Ok => False, Error => Nonfinite (Evals));
                  end if;
                  D (I) := (Fp - Fm) / (Xp - Xm);
                  Div := Fl.Two;
               end;
            end loop;
            G (J) := D (2) + (D (2) - D (1)) / Real (3.0);
         end;
      end loop;
      return (Ok => True, Evaluations => Evals);
   end Gradient_Richardson;
   function Derivative_Richardson
     (F : Scalar_Access; X : Real) return Derivative_Result
   is
      H0    : constant Real := Fl.Sqrt (Fl.Cbrt (Fl.Epsilon));
      H     : Real := H0 * abs X;
      D     : array (1 .. 2) of Real;
      Div   : Real := Fl.One;
      Evals : Count := 0;
   begin
      if not Fl.Is_Finite (X) then
         return (Ok => False, Error => Types.Invalid ("x", "must be finite"));
      end if;
      if H = Fl.Zero then
         H := H0;
      end if;
      for I in 1 .. 2 loop
         declare
            Step : constant Real := H / Div;
            Xp   : constant Real := X + Step;
            Xm   : constant Real := X - Step;
            Fp   : constant Real := F (Xp);
            Fm   : constant Real := F (Xm);
         begin
            Evals := Evals + 2;
            if not Fl.Is_Finite (Fp) or else not Fl.Is_Finite (Fm) then
               return (Ok => False, Error => Nonfinite (Evals));
            end if;
            D (I) := (Fp - Fm) / (Xp - Xm);
            Div := Fl.Two;
         end;
      end loop;
      return
        (Ok          => True,
         Value       => D (2) + (D (2) - D (1)) / Real (3.0),
         Evaluations => Evals);
   end Derivative_Richardson;
   function Hessian_FD
     (F : Objective_Access; X : in out L.Vector; Hess : in out L.Vector)
      return Eval_Result
   is
      N      : constant Natural := X'Length;
      H0     : constant Real := Fl.Sqrt (Fl.Sqrt (Fl.Epsilon));
      Evals  : Count := 1;
      F0     : Real;
      Failed : Boolean := False;
      function Step (V : Real) return Real;
      function Step (V : Real) return Real is
         H : constant Real := H0 * abs V;
      begin
         return (V + (if H = Fl.Zero then H0 else H)) - V;
      end Step;
      --  f with X(I) = Vi and X(J) = Vj; X is put back afterwards.
      function Sample
        (I : Natural; Vi : Real; J : Natural; Vj : Real) return Real;
      function Sample
        (I : Natural; Vi : Real; J : Natural; Vj : Real) return Real
      is
         Xi : constant Real := X (I);
         Xj : constant Real := X (J);
         V  : Real;
      begin
         X (I) := Vi;
         X (J) := Vj;
         V := F (X);
         X (I) := Xi;
         X (J) := Xj;
         Evals := Evals + 1;
         if not Fl.Is_Finite (V) then
            Failed := True;
         end if;
         return V;
      end Sample;
   begin
      if not X_Ok (X) then
         return Bad_X;
      elsif Long_Long_Integer (Hess'Length) < Long_Long_Integer (N)**2 then
         return Bad_Eval ("hess", "must hold x.len() * x.len() entries");
      end if;
      F0 := F (X);
      if not Fl.Is_Finite (F0) then
         return (Ok => False, Error => Nonfinite (1));
      end if;
      for I in 0 .. N - 1 loop
         declare
            Xi : constant Real := X (I);
            Hi : constant Real := Step (Xi);
            Fp : constant Real := Sample (I, Xi + Hi, I, Xi + Hi);
            Fm : constant Real :=
              (if Failed then Fp else Sample (I, Xi - Hi, I, Xi - Hi));
         begin
            if Failed then
               return (Ok => False, Error => Nonfinite (Evals));
            end if;
            Hess (I * N + I) := (Fp - Fl.Two * F0 + Fm) / (Hi * Hi);
            for J in I + 1 .. N - 1 loop
               declare
                  Xj                : constant Real := X (J);
                  Hj                : constant Real := Step (Xj);
                  Pp, Pm, Mp, Mm, E : Real;
               begin
                  Pp := Sample (I, Xi + Hi, J, Xj + Hj);
                  if not Failed then
                     Pm := Sample (I, Xi + Hi, J, Xj - Hj);
                  end if;
                  if not Failed then
                     Mp := Sample (I, Xi - Hi, J, Xj + Hj);
                  end if;
                  if not Failed then
                     Mm := Sample (I, Xi - Hi, J, Xj - Hj);
                  end if;
                  if Failed then
                     return (Ok => False, Error => Nonfinite (Evals));
                  end if;
                  E := (Pp - Pm - Mp + Mm) / (Real (4.0) * Hi * Hj);
                  Hess (I * N + J) := E;
                  Hess (J * N + I) := E;
               end;
            end loop;
         end;
      end loop;
      return (Ok => True, Evaluations => Evals);
   end Hessian_FD;
end Ricemath_Optim_Small.Generic_Diff;
