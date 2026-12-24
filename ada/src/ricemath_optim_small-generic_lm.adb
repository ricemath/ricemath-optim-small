with Ricemath_Optim_Small.Generic_Floats;
with Ricemath_Optim_Small.Generic_Options;

package body Ricemath_Optim_Small.Generic_Lm is
   package F is new Ricemath_Optim_Small.Generic_Floats (Real);
   package O is new Ricemath_Optim_Small.Generic_Options (Real, Types);
   C_Mu       : constant Long_Float := 1.0E-3;
   C_3        : constant Long_Float := 3.0;
   function Work_Len (M, N : Natural) return Long_Long_Integer
   is (Long_Long_Integer (M)
       * Long_Long_Integer (N)
       + 2 * Long_Long_Integer (M)
       + 2 * Long_Long_Integer (N) * Long_Long_Integer (N)
       + 3 * Long_Long_Integer (N));
   function Bad (Name, Reason : String) return Fit_Result
   is (Ok => False, Error => Types.Invalid (Name, Reason));
   function Finite (V : Vector) return Boolean;
   function Finite (V : Vector) return Boolean is
   begin
      return (for all E of V => F.Is_Finite (E));
   end Finite;
   function Cost (R : Vector) return Real;
   function Cost (R : Vector) return Real is
      S : Real := F.Zero;
   begin
      if not Finite (R) then
         return F.Infinity;
      end if;
      for E of R loop
         S := S + E * E;
      end loop;
      return F.Half * S;
   end Cost;
   function Norm (X : Vector) return Real;
   function Norm (X : Vector) return Real is
      S : Real := F.Zero;
   begin
      for E of X loop
         S := F.Max (S, F.Absolute (E));
      end loop;
      return S;
   end Norm;
   --  a = J^T J and g = J^T r, sums over rising k.
   procedure Normal
     (Jac : Vector; R : Vector; N : Natural; A : out Vector; G : out Vector);
   procedure Normal
     (Jac : Vector; R : Vector; N : Natural; A : out Vector; G : out Vector) is
   begin
      for I in 0 .. N - 1 loop
         G (I) := F.Zero;
         for K in R'Range loop
            G (I) := G (I) + Jac (K * N + I) * R (K);
         end loop;
         for J in 0 .. N - 1 loop
            A (I * N + J) := F.Zero;
            for K in R'Range loop
               A (I * N + J) :=
                 A (I * N + J) + Jac (K * N + I) * Jac (K * N + J);
            end loop;
         end loop;
      end loop;
   end Normal;
   --  Damped step: false when the factor fails (no error then).
   procedure Step
     (A  : Vector;
      Mu : Real;
      G  : Vector;
      Lm : out Vector;
      Dx : out Vector;
      Ok : out Boolean;
      S  : out L.Status);
   procedure Step
     (A  : Vector;
      Mu : Real;
      G  : Vector;
      Lm : out Vector;
      Dx : out Vector;
      Ok : out Boolean;
      S  : out L.Status)
   is
      N : constant Natural := G'Length;
   begin
      Lm := A;
      for I in 0 .. N - 1 loop
         Lm (I * N + I) := Lm (I * N + I) + Mu;
      end loop;
      L.Cholesky_Factor (Lm, N, S);
      Ok := S.Ok;
      S := (Ok => True);
      if Ok then
         for I in G'Range loop
            Dx (I) := -G (I);
         end loop;
         L.Cholesky_Solve (Lm, N, Dx, S);
      end if;
   end Step;
   function Check_Inputs
     (X           : Vector;
      M           : Natural;
      Options     : Types.Options_Type;
      Work_Length : Natural) return Fit_Result;
   function Check_Inputs
     (X           : Vector;
      M           : Natural;
      Options     : Types.Options_Type;
      Work_Length : Natural) return Fit_Result
   is
      N : constant Natural := X'Length;
      V : Types.Result;
   begin
      if N = 0 or else not Finite (X) then
         return Bad ("x", "must be nonempty and finite");
      elsif M < N then
         return Bad ("m", "must be at least x.len()");
      end if;
      V := O.Validate (Options);
      if not V.Ok then
         return (Ok => False, Error => V.Error);
      elsif Long_Long_Integer (Work_Length) < Work_Len (M, N) then
         return Bad ("work", "must hold lm_work_len(m, n) entries");
      end if;
      return (Ok => True, Item => (others => <>));
   end Check_Inputs;
   --  Forward differences, h0 = sqrt (epsilon); X is restored.
   procedure Jacobian_FD
     (Residual : Residual_Access;
      X        : in out Vector;
      R0       : Vector;
      Jac      : out Vector;
      Evals    : out Count;
      Err      : out L.Status);
   procedure Jacobian_FD
     (Residual : Residual_Access;
      X        : in out Vector;
      R0       : Vector;
      Jac      : out Vector;
      Evals    : out Count;
      Err      : out L.Status)
   is
      N    : constant Natural := X'Length;
      H0   : constant Real := F.Sqrt (F.Epsilon);
      Work : Vector (R0'Range);
      Xj   : Real;
      H    : Real;
   begin
      Evals := 0;
      Err := (Ok => True);
      for J in X'Range loop
         Xj := X (J);
         H := H0 * F.Absolute (Xj);
         if H = F.Zero then
            H := H0;
         end if;
         X (J) := Xj + H;
         H := X (J) - Xj;
         Residual.all (X, Work);
         X (J) := Xj;
         Evals := Evals + 1;
         if not Finite (Work) then
            Err :=
              (Ok    => False,
               Error => (Kind => Non_Finite_Value, NF_Evaluations => Evals));
            return;
         end if;
         for K in R0'Range loop
            Jac (K * N + J) := (Work (K) - R0 (K)) / H;
         end loop;
      end loop;
   end Jacobian_FD;
   type Jac_Callback is access procedure (X : Vector; J : out Vector);
   function Solve
     (Residual : Residual_Access;
      Jacobian : Jac_Callback;
      Weights  : Vector;
      X        : in out Vector;
      M        : Natural;
      Options  : Types.Options_Type) return Fit_Result;
   function Solve
     (Residual : Residual_Access;
      Jacobian : Jac_Callback;
      Weights  : Vector;
      X        : in out Vector;
      M        : Natural;
      Options  : Types.Options_Type) return Fit_Result
   is
      N                          : constant Natural := X'Length;
      Jac                        : Vector (0 .. M * N - 1);
      R, Rn                      : Vector (0 .. M - 1);
      A, Lm                      : Vector (0 .. N * N - 1);
      G, Dx, Xn                  : Vector (0 .. N - 1);
      Fit                        : Types.Minimum_Type;
      Mu, Nu, Next, Pred, Rho, T : Real;
      Ok                         : Boolean;
      S                          : L.Status;
      procedure Call_R (V : Vector; Out_R : out Vector);
      procedure Call_R (V : Vector; Out_R : out Vector) is
      begin
         Residual.all (V, Out_R);
         for K in Weights'Range loop
            Out_R (K) := Out_R (K) * F.Sqrt (Weights (K));
         end loop;
      end Call_R;
      --  Jacobian at X for the residual R; adds its evaluations.
      procedure Eval_Jac;
      procedure Eval_Jac is
         Evals : Count := 0;
      begin
         if Jacobian = null then
            Jacobian_FD (Residual, X, R, Jac, Evals, S);
         else
            Jacobian.all (X, Jac);
            for K in Weights'Range loop
               for J in 0 .. N - 1 loop
                  Jac (K * N + J) := Jac (K * N + J) * F.Sqrt (Weights (K));
               end loop;
            end loop;
         end if;
         Fit.Evaluations := Fit.Evaluations + Evals;
      end Eval_Jac;
   begin
      Call_R (X, R);
      if not Finite (R) then
         return
           (Ok    => False,
            Error => (Kind => Non_Finite_Value, NF_Evaluations => 1));
      end if;
      Fit := (Cost (R), 0, 1, 1, Gradient);
      S := (Ok => True);
      Eval_Jac;
      if not S.Ok then
         return (Ok => False, Error => S.Error);
      end if;
      Normal (Jac, R, N, A, G);
      Mu := F.Zero;
      for I in 0 .. N - 1 loop
         Mu := F.Max (Mu, A (I * N + I));
      end loop;
      Mu := Real (C_Mu) * Mu;
      Nu := F.Two;
      loop
         if Norm (G) <= Options.Gtol then
            return (Ok => True, Item => Fit);
         elsif Fit.Iterations >= Options.Max_Iter
           or else Fit.Evaluations >= Options.Max_Evals
         then
            return
              (Ok    => False,
               Error =>
                 (Kind           => Iteration_Limit,
                  X              => F.NaN,
                  Value          => Fit.Value,
                  IL_Iterations  => Fit.Iterations,
                  IL_Evaluations => Fit.Evaluations));
         end if;
         Fit.Iterations := Fit.Iterations + 1;
         Step (A, Mu, G, Lm, Dx, Ok, S);
         if not S.Ok then
            return (Ok => False, Error => S.Error);
         elsif not Ok then
            Mu := Mu * Nu;
            Nu := F.Two * Nu;
         elsif Norm (Dx)
           <= Options.Xtol_Abs + Options.Xtol_Rel * F.Absolute (Norm (X))
         then
            Fit.Stop := Small_Step;
            return (Ok => True, Item => Fit);
         else
            for I in X'Range loop
               Xn (I) := X (I) + Dx (I);
            end loop;
            Call_R (Xn, Rn);
            Fit.Evaluations := Fit.Evaluations + 1;
            Next := Cost (Rn);
            Pred := F.Zero;
            for I in Dx'Range loop
               Pred := Pred + Dx (I) * (Mu * Dx (I) - G (I));
            end loop;
            Pred := F.Half * Pred;
            Rho := (Fit.Value - Next) / Pred;
            if F.Is_Finite (Next) and then Rho > F.Zero then
               X := Xn;
               R := Rn;
               Fit.Value := Next;
               Eval_Jac;
               if not S.Ok then
                  return (Ok => False, Error => S.Error);
               end if;
               Fit.Jacobians := Fit.Jacobians + 1;
               Normal (Jac, R, N, A, G);
               T := F.Two * Rho - F.One;
               Mu := Mu * F.Max (F.One / Real (C_3), F.One - T * T * T);
               Nu := F.Two;
            else
               Mu := Mu * Nu;
               Nu := F.Two * Nu;
            end if;
         end if;
      end loop;
   end Solve;
   No_Weights : constant Vector (1 .. 0) := [];
   function Run
     (Residual : Residual_Access;
      Jacobian : Jac_Callback;
      Weights  : Vector;
      X        : in out Vector;
      M        : Natural;
      Options  : Types.Options_Type;
      Work     : Vector) return Fit_Result;
   function Run
     (Residual : Residual_Access;
      Jacobian : Jac_Callback;
      Weights  : Vector;
      X        : in out Vector;
      M        : Natural;
      Options  : Types.Options_Type;
      Work     : Vector) return Fit_Result
   is
      Checked : constant Fit_Result :=
        Check_Inputs (X, M, Options, Work'Length);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return Solve (Residual, Jacobian, Weights, X, M, Options);
   end Run;
   function Levenberg_Marquardt
     (Residual : Residual_Access;
      Jacobian : Jacobian_Access;
      X        : in out Vector;
      M        : Natural;
      Options  : Types.Options_Type;
      Work     : Vector) return Fit_Result
   is (Run
         (Residual, Jac_Callback (Jacobian), No_Weights, X, M, Options, Work));
   function Levenberg_Marquardt_Weighted
     (Residual : Residual_Access;
      Jacobian : Jacobian_Access;
      Weights  : Vector;
      X        : in out Vector;
      M        : Natural;
      Options  : Types.Options_Type;
      Work     : Vector) return Fit_Result
   is
      Checked : constant Fit_Result :=
        Check_Inputs (X, M, Options, Work'Length);
   begin
      if not Checked.Ok then
         return Checked;
      elsif Weights'Length /= M
        or else not (for all W of Weights =>
                       F.Is_Finite (W) and then W >= F.Zero)
      then
         return Bad ("weights", "must have m finite nonnegative entries");
      end if;
      return Solve (Residual, Jac_Callback (Jacobian), Weights, X, M, Options);
   end Levenberg_Marquardt_Weighted;
   function Levenberg_Marquardt_FD
     (Residual : Residual_Access;
      X        : in out Vector;
      M        : Natural;
      Options  : Types.Options_Type;
      Work     : Vector) return Fit_Result
   is (Run (Residual, null, No_Weights, X, M, Options, Work));
   function Robust_Work_Len (M, N : Natural) return Long_Long_Integer
   is (Work_Len (M, N) + 2 * Long_Long_Integer (M) + Long_Long_Integer (N));
   --  The loss rho (z) and its slope rho' (z), z = (r / scale)^2.
   procedure Loss_Terms (Loss : Loss_Kind; Z : Real; Rho, Slope : out Real);
   procedure Loss_Terms (Loss : Loss_Kind; Z : Real; Rho, Slope : out Real) is
   begin
      case Loss is
         when Soft_L1 =>
            declare
               S : constant Real := F.Sqrt (F.One + Z);
            begin
               Rho := F.Two * (Z / (S + F.One));
               Slope := F.One / S;
            end;

         when Huber   =>
            if Z > F.One then
               Rho := F.Two * F.Sqrt (Z) - F.One;
               Slope := F.One / F.Sqrt (Z);
            else
               Rho := Z;
               Slope := F.One;
            end if;

         when Linear  =>
            Rho := Z;
            Slope := F.One;

         when Cauchy  =>
            Rho := F.Log1p (Z);
            Slope := F.One / (F.One + Z);

         when Arctan  =>
            Rho := F.Atan (Z);
            Slope := F.One / (F.One + Z * Z);
      end case;
   end Loss_Terms;
   function Robust_Cost
     (R : Vector; W : in out Vector; Loss : Loss_Kind; Scale : Real)
      return Real;
   function Robust_Cost
     (R : Vector; W : in out Vector; Loss : Loss_Kind; Scale : Real)
      return Real
   is
      Sum : Real := F.Zero;
      Rho : Real;
   begin
      for K in R'Range loop
         declare
            Q : constant Real := R (K) / Scale;
         begin
            Loss_Terms (Loss, Q * Q, Rho, W (K));
            Sum := Sum + F.Half * Scale * Scale * Rho;
         end;
      end loop;
      return Sum;
   end Robust_Cost;
   --  Step and cost changes meet the relative tolerances (as the Rust crate).
   function Converged
     (X, Prev : Vector; Options : Types.Options_Type; Old, Now : Real)
      return Boolean;
   function Converged
     (X, Prev : Vector; Options : Types.Options_Type; Old, Now : Real)
      return Boolean
   is
      Change : Real := F.Zero;
   begin
      for I in X'Range loop
         Change := F.Max (Change, abs (X (I) - Prev (I)));
      end loop;
      return
        Change <= Options.Xtol_Rel * (F.One + Norm (X))
        and then abs (Now - Old) <= Options.Ftol_Rel * (F.One + abs Now);
   end Converged;
   function Levenberg_Marquardt_Robust
     (Residual : Residual_Access;
      Jacobian : Jacobian_Access;
      Loss     : Loss_Kind;
      F_Scale  : Real;
      X        : in out Vector;
      M        : Natural;
      Options  : Types.Options_Type;
      Work     : Vector) return Fit_Result
   is
      Checked : constant Fit_Result :=
        Check_Inputs (X, M, Options, Work'Length);
      N       : constant Natural := X'Length;
   begin
      if not Checked.Ok then
         return Checked;
      elsif Long_Long_Integer (Work'Length) < Robust_Work_Len (M, N) then
         return Bad ("work", "too short for robust LM");
      elsif not F.Is_Finite (F_Scale) or else F_Scale <= F.Zero then
         return Bad ("f_scale", "must be finite and positive");
      elsif Loss = Linear then
         return Levenberg_Marquardt (Residual, Jacobian, X, M, Options, Work);
      end if;
      declare
         R    : Vector (0 .. M - 1);
         W    : Vector (0 .. M - 1);
         Prev : Vector (0 .. N - 1);
         Fit  : Types.Minimum_Type;
      begin
         Residual (X, R);
         if not Finite (R) then
            return
              (Ok    => False,
               Error => (Kind => Non_Finite_Value, NF_Evaluations => 1));
         end if;
         Fit :=
           (Value       => Robust_Cost (R, W, Loss, F_Scale),
            Iterations  => 0,
            Evaluations => 1,
            Jacobians   => 0,
            Stop        => Tolerance);
         while Fit.Iterations < Options.Max_Iter
           and then Options.Max_Evals > 0
           and then Fit.Evaluations < Options.Max_Evals - 1
         loop
            Prev := X;
            declare
               Old       : constant Real := Fit.Value;
               Inner     : Types.Options_Type := Options;
               Done      : Fit_Result;
               Ev        : Count;
               Exhausted : Boolean := False;
            begin
               Inner.Max_Evals := Options.Max_Evals - Fit.Evaluations - 1;
               Done :=
                 Levenberg_Marquardt_Weighted
                   (Residual, Jacobian, W, X, M, Inner, Work);
               Fit.Iterations := Fit.Iterations + 1;
               if Done.Ok then
                  Ev := Done.Item.Evaluations;
                  Fit.Jacobians := Fit.Jacobians + Done.Item.Jacobians;
               elsif Done.Error.Kind = Iteration_Limit then
                  Ev := Done.Error.IL_Evaluations;
                  Exhausted := True;
               else
                  return Done;
               end if;
               Residual (X, R);
               Fit.Evaluations := Fit.Evaluations + Ev + 1;
               Fit.Value := Robust_Cost (R, W, Loss, F_Scale);
               if not Exhausted
                 and then Converged (X, Prev, Options, Old, Fit.Value)
               then
                  return (Ok => True, Item => Fit);
               end if;
               exit when Exhausted;
            end;
         end loop;
         return
           (Ok    => False,
            Error =>
              (Kind           => Iteration_Limit,
               X              => F.NaN,
               Value          => Fit.Value,
               IL_Iterations  => Fit.Iterations,
               IL_Evaluations => Fit.Evaluations));
      end;
   end Levenberg_Marquardt_Robust;
end Ricemath_Optim_Small.Generic_Lm;
