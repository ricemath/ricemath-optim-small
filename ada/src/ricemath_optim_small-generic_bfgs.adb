with Ricemath_Optim_Small.Generic_Floats;
with Ricemath_Optim_Small.Generic_Options;

package body Ricemath_Optim_Small.Generic_Bfgs is
   package F is new Ricemath_Optim_Small.Generic_Floats (Real);
   package O is new Ricemath_Optim_Small.Generic_Options (Real, Types);

   Line_Calls : constant := 30;

   function Bfgs_Work_Len (N : Natural) return Long_Long_Integer
   is (Long_Long_Integer (N)
       * Long_Long_Integer (N)
       + 7 * Long_Long_Integer (N));

   function Bfgs_Fd_Work_Len (N : Natural) return Long_Long_Integer
   is (Bfgs_Work_Len (N) + Long_Long_Integer (N));

   function Lbfgs_Work_Len
     (N : Natural; History : Natural) return Long_Long_Integer
   is (2
       * Long_Long_Integer (History)
       * Long_Long_Integer (N)
       + 2 * Long_Long_Integer (History)
       + 6 * Long_Long_Integer (N));

   function Bad (Name, Reason : String) return Fit_Result
   is (Ok => False, Error => Types.Invalid (Name, Reason));

   function Finite (V : Vector) return Boolean
   is (for all E of V => F.Is_Finite (E));

   --  A sum of counts that stops at the largest count.
   function Add (A, B : Count) return Count
   is (if Count'Last - A < B then Count'Last else A + B);

   type Grad_Ref is
     access procedure (X : Vector; G : in out Vector; Value : out Real);
   type Fd_Ref is access function (X : Vector) return Real;

   type Node is record
      A, V, D : Real;
   end record;

   --  The state of one run. Last = N - 1, Cells = N N - 1 (or -1), Pairs =
   --  History N - 1 and Hist_Last = History - 1 (discriminants stand alone
   --  in a constraint).
   type State
     (N, Last, Cells, Pairs, Hist_Last : Integer;
      Is_Lim                           : Boolean)
   is record
      Grad               : Grad_Ref;
      Fd                 : Fd_Ref;
      X, G, Gn, P, Xn    : Vector (0 .. Last);
      S, Y, Gtmp         : Vector (0 .. Last);
      Scratch            : Vector (0 .. Last);
      H                  : Vector (0 .. Cells);
      Hy                 : Vector (0 .. Last);
      Ps, Py             : Vector (0 .. Pairs);
      Rho, Alpha         : Vector (0 .. Hist_Last);
      Updates            : Natural;
      Filled, Newest, M  : Natural;
      Evals, Grads, Cost : Count;
      Max_Evals          : Count;
   end record;

   function Dot
     (A : Vector; Ao : Natural; B : Vector; N : Natural) return Real;
   function Dot (A : Vector; Ao : Natural; B : Vector; N : Natural) return Real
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

   procedure Probe (S : in out State; A : Real; Node_Out : out Node);
   procedure Probe (S : in out State; A : Real; Node_Out : out Node) is
      V, D : Real;
   begin
      for J in 0 .. S.Last loop
         S.Xn (J) := S.X (J) + A * S.P (J);
      end loop;
      Tick (S);
      Eval (S, True, V);
      D := Dot (S.Gn, 0, S.P, S.N);
      if F.Is_Finite (V) and then F.Is_Finite (D) and then Finite (S.Gn) then
         Node_Out := (A => A, V => V, D => D);
      else
         Node_Out := (A => A, V => F.Infinity, D => F.NaN);
      end if;
   end Probe;

   function Interpolate (Lo, Hi : Node) return Real;
   function Interpolate (Lo, Hi : Node) return Real is
      A      : Real := Lo.A + F.Half * (Hi.A - Lo.A);
      E1     : Real;
      E2     : Real;
      Disc   : Real;
      C      : Real;
      Margin : constant Real := 0.1 * F.Absolute (Hi.A - Lo.A);
      Low    : constant Real := (if Lo.A < Hi.A then Lo.A else Hi.A);
      High   : constant Real := (if Lo.A < Hi.A then Hi.A else Lo.A);
   begin
      if F.Is_Finite (Hi.V) and then F.Is_Finite (Hi.D) then
         E1 := Lo.D + Hi.D - 3.0 * (Lo.V - Hi.V) / (Lo.A - Hi.A);
         Disc := E1 * E1 - Lo.D * Hi.D;
         if Disc >= F.Zero then
            E2 := (if Hi.A > Lo.A then F.Sqrt (Disc) else -F.Sqrt (Disc));
            C :=
              Hi.A
              - (Hi.A - Lo.A) * (Hi.D + E2 - E1) / (Hi.D - Lo.D + F.Two * E2);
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
     (S          : in out State;
      F0, D0, A0 : Real;
      Found      : out Boolean;
      Fnew       : out Real);
   procedure Wolfe
     (S          : in out State;
      F0, D0, A0 : Real;
      Found      : out Boolean;
      Fnew       : out Real)
   is
      C1        : constant Real := 1.0E-4;
      Slope     : constant Real := -0.9 * D0;
      Calls     : Natural := 0;
      A         : Real := A0;
      Lo        : Node := (A => F.Zero, V => F0, D => D0);
      Hi        : Node := Lo;
      Nd        : Node;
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
      if S.Filled = 0 then
         return;
      end if;
      for K in 0 .. S.Filled - 1 loop
         I := Slot (S, K);
         S.Alpha (I) := S.Rho (I) * Dot (S.Ps, I * S.N, S.P, S.N);
         for J in 0 .. S.Last loop
            S.P (J) := S.P (J) - S.Alpha (I) * S.Py (I * S.N + J);
         end loop;
      end loop;
      I := Slot (S, 0);
      Gamma :=
        Dot (S.Ps, I * S.N, S.Py (I * S.N .. I * S.N + S.Last), S.N)
        / Dot (S.Py, I * S.N, S.Py (I * S.N .. I * S.N + S.Last), S.N);
      for J in 0 .. S.Last loop
         S.P (J) := S.P (J) * Gamma;
      end loop;
      for K in reverse 0 .. S.Filled - 1 loop
         I := Slot (S, K);
         Beta := S.Rho (I) * Dot (S.Py, I * S.N, S.P, S.N);
         for J in 0 .. S.Last loop
            S.P (J) := S.P (J) + S.Ps (I * S.N + J) * (S.Alpha (I) - Beta);
         end loop;
      end loop;
   end Two_Loop;

   procedure Reset (S : in out State);
   procedure Reset (S : in out State) is
   begin
      if S.Is_Lim then
         S.Filled := 0;
         return;
      end if;
      for I in 0 .. S.Last loop
         for J in 0 .. S.Last loop
            S.H (I * S.N + J) := (if I = J then F.One else F.Zero);
         end loop;
      end loop;
      S.Updates := 0;
   end Reset;

   function Is_Identity (S : State) return Boolean
   is (if S.Is_Lim then S.Filled = 0 else S.Updates = 0);

   --  P = -H g.
   procedure Direction (S : in out State);
   procedure Direction (S : in out State) is
   begin
      S.P := S.G;
      if S.Is_Lim then
         Two_Loop (S);
         for J in 0 .. S.Last loop
            S.P (J) := -S.P (J);
         end loop;
      else
         for I in 0 .. S.Last loop
            S.Gtmp (I) := -Dot (S.H, I * S.N, S.G, S.N);
         end loop;
         S.P := S.Gtmp;
      end if;
   end Direction;

   procedure Push (S : in out State; Rho : Real);
   procedure Push (S : in out State; Rho : Real) is
      I : Natural;
   begin
      S.Newest := (S.Newest + 1) mod S.M;
      I := S.Newest;
      for J in 0 .. S.Last loop
         S.Ps (I * S.N + J) := S.S (J);
         S.Py (I * S.N + J) := S.Y (J);
      end loop;
      S.Rho (I) := Rho;
      S.Filled := Natural'Min (S.Filled + 1, S.M);
   end Push;

   procedure Full_Update (S : in out State; Sy, Rho : Real);
   procedure Full_Update (S : in out State; Sy, Rho : Real) is
      Gamma : Real;
      C     : Real;
   begin
      if S.Updates = 0 then
         Gamma := Sy / Dot (S.Y, 0, S.Y, S.N);
         for K in S.H'Range loop
            S.H (K) := S.H (K) * Gamma;
         end loop;
      end if;
      for I in 0 .. S.Last loop
         S.Hy (I) := Dot (S.H, I * S.N, S.Y, S.N);
      end loop;
      C := Rho * Rho * Dot (S.Y, 0, S.Hy, S.N) + Rho;
      for I in 0 .. S.Last loop
         for J in 0 .. S.Last loop
            S.H (I * S.N + J) :=
              S.H (I * S.N + J)
              - Rho * (S.S (I) * S.Hy (J) + S.Hy (I) * S.S (J))
              + C * S.S (I) * S.S (J);
         end loop;
      end loop;
      S.Updates := S.Updates + 1;
   end Full_Update;

   procedure Update (S : in out State);
   procedure Update (S : in out State) is
      Sy : constant Real := Dot (S.S, 0, S.Y, S.N);
   begin
      if Sy
        <= F.Epsilon
           * F.Sqrt (Dot (S.Y, 0, S.Y, S.N))
           * F.Sqrt (Dot (S.S, 0, S.S, S.N))
        or else F.Is_Nan (Sy)
      then
         return;
      end if;
      if S.Is_Lim then
         Push (S, F.One / Sy);
      else
         Full_Update (S, Sy, F.One / Sy);
      end if;
   end Update;

   function Limit (S : State; Fx : Real; Iters : Count) return Fit_Result
   is (Ok    => False,
       Error =>
         (Kind           => Iteration_Limit,
          X              => (if S.N > 0 then S.X (0) else F.NaN),
          Value          => Fx,
          IL_Iterations  => Iters,
          IL_Evaluations => S.Evals));

   function Done
     (S : State; Fx : Real; Iters : Count; Why : Stop_Kind) return Fit_Result
   is (Ok   => True,
       Item =>
         (Value       => Fx,
          Iterations  => Iters,
          Evaluations => S.Evals,
          Jacobians   => S.Grads,
          Stop        => Why));

   --  One line search with restarts; Found is false on failure.
   procedure Search_Step
     (S     : in out State;
      Fx    : Real;
      Fresh : in out Boolean;
      Found : out Boolean;
      Fnew  : out Real);
   procedure Search_Step
     (S     : in out State;
      Fx    : Real;
      Fresh : in out Boolean;
      Found : out Boolean;
      Fnew  : out Real)
   is
      D0 : Real := Dot (S.G, 0, S.P, S.N);
      A0 : Real;

      procedure Steepest;
      procedure Steepest is
      begin
         for J in 0 .. S.Last loop
            S.P (J) := -S.G (J);
         end loop;
         D0 := -Dot (S.G, 0, S.G, S.N);
      end Steepest;
   begin
      if not (D0 <= -F.Min_Positive) then
         Reset (S);
         Fresh := True;
         Steepest;
      end if;
      loop
         A0 :=
           (if Fresh
            then F.Min (F.One, F.One / F.Sqrt (Dot (S.G, 0, S.G, S.N)))
            else F.One);
         Wolfe (S, Fx, D0, A0, Found, Fnew);
         exit when Found or else Is_Identity (S) or else Spent (S);
         Reset (S);
         Fresh := True;
         Steepest;
      end loop;
   end Search_Step;

   function Run
     (S : in out State; Options : Types.Options_Type) return Fit_Result;
   function Run
     (S : in out State; Options : Types.Options_Type) return Fit_Result
   is
      Fx, Fnew         : Real;
      Iters            : Count := 0;
      Fresh            : Boolean := True;
      Found            : Boolean;
      Small_F, Small_X : Boolean;
   begin
      Tick (S);
      Eval (S, False, Fx);
      if not F.Is_Finite (Fx) or else not Finite (S.G) then
         return
           (Ok    => False,
            Error => (Kind => Non_Finite_Value, NF_Evaluations => S.Evals));
      end if;
      loop
         if Norm_Inf (S.G) <= Options.Gtol then
            return Done (S, Fx, Iters, Gradient);
         end if;
         if Iters >= Options.Max_Iter or else Spent (S) then
            return Limit (S, Fx, Iters);
         end if;
         Iters := Iters + 1;
         Direction (S);
         Search_Step (S, Fx, Fresh, Found, Fnew);
         if not Found then
            return Limit (S, Fx, Iters - 1);
         end if;
         for J in 0 .. S.Last loop
            S.S (J) := S.Xn (J) - S.X (J);
            S.Y (J) := S.Gn (J) - S.G (J);
         end loop;
         Update (S);
         Fresh := False;
         Small_F :=
           F.Absolute (Fx - Fnew)
           <= Options.Ftol_Abs + Options.Ftol_Rel * F.Absolute (Fnew);
         Small_X :=
           Norm_Inf (S.S)
           <= Options.Xtol_Abs + Options.Xtol_Rel * Norm_Inf (S.Xn);
         S.X := S.Xn;
         S.G := S.Gn;
         Fx := Fnew;
         if Norm_Inf (S.G) <= Options.Gtol then
            return Done (S, Fx, Iters, Gradient);
         end if;
         if Small_F and then Small_X then
            return Done (S, Fx, Iters, Tolerance);
         end if;
      end loop;
   end Run;

   --  The checks and the run for the three public functions.
   function Core
     (Grad    : Grad_Ref;
      Fd      : Fd_Ref;
      X       : in out Vector;
      History : Natural;
      Full    : Boolean;
      Options : Types.Options_Type;
      Work    : in out Vector) return Fit_Result;
   function Core
     (Grad    : Grad_Ref;
      Fd      : Fd_Ref;
      X       : in out Vector;
      History : Natural;
      Full    : Boolean;
      Options : Types.Options_Type;
      Work    : in out Vector) return Fit_Result
   is
      N     : constant Natural := X'Length;
      Valid : constant Types.Result := O.Validate (Options);
      Need  : constant Long_Long_Integer :=
        (if not Full
         then Lbfgs_Work_Len (N, History)
         elsif Fd /= null
         then Bfgs_Fd_Work_Len (N)
         else Bfgs_Work_Len (N));
   begin
      if N = 0 or else not Finite (X) then
         return Bad ("x", "must not be empty and must be finite");
      end if;
      if not Valid.Ok then
         return (Ok => False, Error => Valid.Error);
      end if;
      if not Full and then History = 0 then
         return Bad ("history", "must be at least 1");
      end if;
      if Long_Long_Integer (Work'Length) < Need then
         return Bad ("work", "must hold the work length of the function");
      end if;
      declare
         Cells  : constant Integer := (if Full then N * N - 1 else -1);
         Hist   : constant Integer := (if Full then 0 else History);
         Mem    :
           State
             (N => N,
              Last => N - 1,
              Cells => Cells,
              Pairs => Hist * N - 1,
              Hist_Last => Hist - 1,
              Is_Lim => not Full);
         Result : Fit_Result;
      begin
         Mem.Grad := Grad;
         Mem.Fd := Fd;
         Mem.X := X;
         Mem.G := [others => F.Zero];
         Mem.Gn := [others => F.Zero];
         Mem.P := [others => F.Zero];
         Mem.Xn := X;
         Mem.S := [others => F.Zero];
         Mem.Y := [others => F.Zero];
         Mem.Gtmp := [others => F.Zero];
         Mem.Scratch := X;
         Mem.Hy := [others => F.Zero];
         Mem.H := [others => F.Zero];
         Mem.Ps := [others => F.Zero];
         Mem.Py := [others => F.Zero];
         Mem.Rho := [others => F.Zero];
         Mem.Alpha := [others => F.Zero];
         Mem.Updates := 0;
         Mem.Filled := 0;
         Mem.M := Natural'Max (Hist, 1);
         Mem.Newest := Mem.M - 1;
         Mem.Evals := 0;
         Mem.Grads := 0;
         Mem.Cost := (if Fd /= null then Count (2 * N + 1) else 1);
         Mem.Max_Evals := Options.Max_Evals;
         Reset (Mem);
         Result := Run (Mem, Options);
         X := Mem.X;
         for K in 0 .. Cells loop
            Work (Work'First + K) := Mem.H (K);
         end loop;
         return Result;
      end;
   end Core;

   function Bfgs
     (Objective : Gradient_Access;
      X         : in out Vector;
      Options   : Types.Options_Type;
      Work      : in out Vector) return Fit_Result
   is (Core (Grad_Ref (Objective), null, X, 0, True, Options, Work));

   function Bfgs_Fd
     (Objective : Objective_Access;
      X         : in out Vector;
      Options   : Types.Options_Type;
      Work      : in out Vector) return Fit_Result
   is (Core (null, Fd_Ref (Objective), X, 0, True, Options, Work));

   function Lbfgs
     (Objective : Gradient_Access;
      X         : in out Vector;
      History   : Natural;
      Options   : Types.Options_Type;
      Work      : in out Vector) return Fit_Result
   is (Core (Grad_Ref (Objective), null, X, History, False, Options, Work));
end Ricemath_Optim_Small.Generic_Bfgs;
