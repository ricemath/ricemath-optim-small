with Ricemath_Optim_Small.Generic_Floats;
with Ricemath_Optim_Small.Generic_Options;

package body Ricemath_Optim_Small.Generic_Lm is
   package F is new Ricemath_Optim_Small.Generic_Floats (Real);
   package O is new Ricemath_Optim_Small.Generic_Options (Real, Types);
   C_Mu : constant Long_Float := 1.0E-3;
   C_3  : constant Long_Float := 3.0;
   function Work_Len (M, N : Natural) return Long_Long_Integer
   is (Long_Long_Integer (M) * Long_Long_Integer (N)
       + 2 * Long_Long_Integer (M)
       + 2 * Long_Long_Integer (N) * Long_Long_Integer (N)
       + 3 * Long_Long_Integer (N));
   function Bad (Name, Reason : String) return Fit_Result
   is (Ok => False, Error => Types.Invalid (Name, Reason));
   function Finite (V : Vector) return Boolean is
   begin
      return (for all E of V => F.Is_Finite (E));
   end Finite;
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
     (X : Vector; M : Natural; Options : Types.Options_Type; Work_Length : Natural)
      return Fit_Result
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
            Err := (Ok => False,
                    Error => (Kind => Non_Finite_Value, NF_Evaluations => Evals));
            return;
         end if;
         for K in R0'Range loop
            Jac (K * N + J) := (Work (K) - R0 (K)) / H;
         end loop;
      end loop;
   end Jacobian_FD;
