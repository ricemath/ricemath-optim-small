with Ricemath_Optim_Small.Generic_Floats;
with Ricemath_Optim_Small.Generic_Options;

package body Ricemath_Optim_Small.Generic_Bfgs is
   package F is new Ricemath_Optim_Small.Generic_Floats (Real);
   package O is new Ricemath_Optim_Small.Generic_Options (Real, Types);

   Line_Calls : constant := 30;

   function Bfgs_Work_Len (N : Natural) return Long_Long_Integer
   is (Long_Long_Integer (N) * Long_Long_Integer (N)
       + 7 * Long_Long_Integer (N));

   function Bfgs_Fd_Work_Len (N : Natural) return Long_Long_Integer
   is (Bfgs_Work_Len (N) + Long_Long_Integer (N));

   function Lbfgs_Work_Len
     (N : Natural; History : Natural) return Long_Long_Integer
   is (2 * Long_Long_Integer (History) * Long_Long_Integer (N)
       + 2 * Long_Long_Integer (History)
       + 6 * Long_Long_Integer (N));

   function Bad (Name, Reason : String) return Fit_Result
   is (Ok => False, Error => Types.Invalid (Name, Reason));

   function Finite (V : Vector) return Boolean
   is (for all E of V => F.Is_Finite (E));

   --  A sum of counts that stops at the largest count.
   function Add (A, B : Count) return Count
   is (if Count'Last - A < B then Count'Last else A + B);

   type Grad_Ref is access procedure
     (X : Vector; G : in out Vector; Value : out Real);
   type Fd_Ref is access function (X : Vector) return Real;

   type Node is record
      A, V, D : Real;
   end record;

   --  The state of one run. Last = N - 1, Cells = N N - 1 (or -1), Pairs =
   --  History N - 1 and Hist_Last = History - 1 (discriminants stand alone
   --  in a constraint).
   type State
     (N, Last, Cells, Pairs, Hist_Last : Integer; Limited : Boolean)
   is record
      Grad                 : Grad_Ref;
      Fd                   : Fd_Ref;
      X, G, Gn, P, Xn      : Vector (0 .. Last);
      S, Y, Gtmp           : Vector (0 .. Last);
      Scratch              : Vector (0 .. Last);
      H                    : Vector (0 .. Cells);
      Hy                   : Vector (0 .. Last);
      Ps, Py               : Vector (0 .. Pairs);
      Rho, Alpha           : Vector (0 .. Hist_Last);
      Updates              : Natural;
      Count, Newest, M     : Natural;
      Evals, Grads, Cost   : Count;
      Max_Evals            : Count;
   end record;

   function Dot (A : Vector; Ao : Natural; B : Vector; N : Natural)
     return Real;
   function Dot (A : Vector; Ao : Natural; B : Vector; N : Natural)
     return Real
   is
      Sum : Real := F.Zero;
   begin
      for J in 0 .. N - 1 loop
         Sum := Sum + A (Ao + J) * B (B'First + J);
      end loop;
      return Sum;
   end Dot;

   function Norm_Inf (A : Vector) return Real;
   function Norm_Inf (A : Vector) return Real is
      M : Real := F.Zero;
   begin
      for E of A loop
         M := (if M > F.Absolute (E) then M else F.Absolute (E));
      end loop;
      return M;
   end Norm_Inf;

   function Spent (S : State) return Boolean
   is (S.Evals >= S.Max_Evals);

   procedure Tick (S : in out State);
   procedure Tick (S : in out State) is
   begin
      S.Evals := Add (S.Evals, S.Cost);
      S.Grads := Add (S.Grads, 1);
   end Tick;

   --  The central-difference gradient of the fd version, in Gtmp.
   procedure Difference (S : in out State; Ok : out Boolean);
   procedure Difference (S : in out State; Ok : out Boolean) is
      H0     : constant Real := F.Cbrt (F.Epsilon);
      Xj, H  : Real;
      Xp, Xm : Real;
      Fp, Fm : Real;
   begin
      Ok := True;
      for J in 0 .. S.Last loop
         Xj := S.Scratch (J);
         H := H0 * F.Absolute (Xj);
         if H = F.Zero then
            H := H0;
         end if;
         Xp := Xj + H;
         Xm := Xj - H;
         S.Scratch (J) := Xp;
         Fp := S.Fd (S.Scratch);
         S.Scratch (J) := Xm;
         Fm := S.Fd (S.Scratch);
         S.Scratch (J) := Xj;
         if not F.Is_Finite (Fp) or else not F.Is_Finite (Fm) then
            Ok := False;
            return;
         end if;
         S.Gtmp (J) := (Fp - Fm) / (Xp - Xm);
      end loop;
   end Difference;

   --  Value and gradient at the trial point (Trial) or at X.
   procedure Eval (S : in out State; Trial : Boolean; Value : out Real);
   procedure Eval (S : in out State; Trial : Boolean; Value : out Real) is
      Ok : Boolean;
   begin
      if S.Fd = null then
         if Trial then
            S.Grad (S.Xn, S.Gn, Value);
         else
            S.Grad (S.X, S.G, Value);
         end if;
         return;
      end if;
      S.Scratch := (if Trial then S.Xn else S.X);
      Value := S.Fd (S.Scratch);
      Difference (S, Ok);
      if not Ok then
         Value := F.NaN;
      elsif Trial then
         S.Gn := S.Gtmp;
      else
         S.G := S.Gtmp;
      end if;
   end Eval;

   procedure Probe
     (S : in out State; A : Real; Node_Out : out Node);
   procedure Probe (S : in out State; A : Real; Node_Out : out Node) is
      V, D : Real;
   begin
      for J in 0 .. S.Last loop
         S.Xn (J) := S.X (J) + A * S.P (J);
      end loop;
      Tick (S);
      Eval (S, True, V);
      D := Dot (S.Gn, 0, S.P, S.N);
      if F.Is_Finite (V) and then F.Is_Finite (D) and then Finite (S.Gn)
      then
         Node_Out := (A => A, V => V, D => D);
      else
         Node_Out := (A => A, V => F.Infinity, D => F.NaN);
      end if;
   end Probe;

   function Interpolate (Lo, Hi : Node) return Real;
   function Interpolate (Lo, Hi : Node) return Real is
      A    : Real := Lo.A + F.Half * (Hi.A - Lo.A);
      E1   : Real;
      E2   : Real;
      Disc : Real;
      C    : Real;
      Margin : constant Real := 0.1 * F.Absolute (Hi.A - Lo.A);
      Low  : constant Real := (if Lo.A < Hi.A then Lo.A else Hi.A);
      High : constant Real := (if Lo.A < Hi.A then Hi.A else Lo.A);
   begin
      if F.Is_Finite (Hi.V) and then F.Is_Finite (Hi.D) then
         E1 := Lo.D + Hi.D - 3.0 * (Lo.V - Hi.V) / (Lo.A - Hi.A);
         Disc := E1 * E1 - Lo.D * Hi.D;
         if Disc >= F.Zero then
            E2 := (if Hi.A > Lo.A then F.Sqrt (Disc) else -F.Sqrt (Disc));
            C :=
              Hi.A - (Hi.A - Lo.A) * (Hi.D + E2 - E1)
                / (Hi.D - Lo.D + F.Two * E2);
            if F.Is_Finite (C) then
               A := C;
            end if;
         end if;
      end if;
      return F.Min (F.Max (A, Low + Margin), High - Margin);
   end Interpolate;

   --  Strong Wolfe line search from X along P; Found is false when no
   --  point fits. Xn and Gn hold the accepted point.
   procedure Wolfe
     (S : in out State; F0, D0, A0 : Real; Found : out Boolean;
      Fnew : out Real);
   procedure Wolfe
     (S : in out State; F0, D0, A0 : Real; Found : out Boolean;
      Fnew : out Real)
   is
      C1    : constant Real := 1.0E-4;
      Slope : constant Real := -0.9 * D0;
      Calls : Natural := 0;
      A     : Real := A0;
      Lo    : Node := (A => F.Zero, V => F0, D => D0);
      Hi    : Node := Lo;
      Nd    : Node;
      Bracketed : Boolean := False;

      function Limit (T : Real) return Real
      is (F0 + C1 * T * D0 + 4.0 * F.Epsilon * F.Absolute (F0));
   begin
      Found := False;
      Fnew := F.NaN;
      while not Bracketed loop
         if Calls >= Line_Calls or else Spent (S) then
            return;
         end if;
         Calls := Calls + 1;
         Probe (S, A, Nd);
         if not (Nd.V <= Limit (A))
           or else (Nd.V >= Lo.V and then Lo.A > F.Zero)
         then
            Hi := Nd;
            Bracketed := True;
         elsif F.Absolute (Nd.D) <= Slope then
            Found := True;
            Fnew := Nd.V;
            return;
         elsif Nd.D >= F.Zero then
            Hi := Lo;
            Lo := Nd;
            Bracketed := True;
         else
            Lo := Nd;
            A := A * F.Two;
         end if;
      end loop;
      loop
         if Calls >= Line_Calls or else Spent (S) then
            return;
         end if;
         Calls := Calls + 1;
         A := Interpolate (Lo, Hi);
         Probe (S, A, Nd);
         if not (Nd.V <= Limit (A)) or else Nd.V >= Lo.V then
            Hi := Nd;
         else
            if F.Absolute (Nd.D) <= Slope then
               Found := True;
               Fnew := Nd.V;
               return;
            end if;
            if Nd.D * (Hi.A - Lo.A) >= F.Zero then
               Hi := Lo;
            end if;
            Lo := Nd;
         end if;
      end loop;
   end Wolfe;

   function Slot (S : State; K : Natural) return Natural
   is ((S.Newest + S.M - K) mod S.M);

   --  The two-loop product of L-BFGS: P holds g on entry, H g on return.
   procedure Two_Loop (S : in out State);
   procedure Two_Loop (S : in out State) is
      I     : Natural;
      Gamma : Real;
      Beta  : Real;
   begin
      if S.Count = 0 then
         return;
      end if;
      for K in 0 .. S.Count - 1 loop
         I := Slot (S, K);
         S.Alpha (I) := S.Rho (I) * Dot (S.Ps, I * S.N, S.P, S.N);
         for J in 0 .. S.Last loop
            S.P (J) := S.P (J) - S.Alpha (I) * S.Py (I * S.N + J);
         end loop;
      end loop;
      I := Slot (S, 0);
      Gamma :=
        Dot (S.Ps, I * S.N, S.Y, 0) * 0.0
        + Dot (S.Ps, I * S.N, S.Py (I * S.N .. I * S.N + S.Last), S.N)
          / Dot (S.Py, I * S.N, S.Py (I * S.N .. I * S.N + S.Last), S.N);
      for J in 0 .. S.Last loop
         S.P (J) := S.P (J) * Gamma;
      end loop;
      for K in reverse 0 .. S.Count - 1 loop
         I := Slot (S, K);
         Beta := S.Rho (I) * Dot (S.Py, I * S.N, S.P, S.N);
         for J in 0 .. S.Last loop
            S.P (J) := S.P (J) + S.Ps (I * S.N + J) * (S.Alpha (I) - Beta);
         end loop;
      end loop;
   end Two_Loop;
