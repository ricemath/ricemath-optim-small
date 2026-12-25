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
      G, Gn, P, Xn, S, Y   : Vector (0 .. Last);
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

   --  The central-difference gradient of the fd version, in Scratch.
   procedure Difference (S : in out State; V : Vector; Ok : out Boolean);
   procedure Difference (S : in out State; V : Vector; Ok : out Boolean) is
      H0         : constant Real := F.Cbrt (F.Epsilon);
      Xj, H      : Real;
      Xp, Xm     : Real;
      Fp, Fm     : Real;
   begin
      Ok := True;
      S.Scratch := V;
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
         S.Gn (J) := (Fp - Fm) / (Xp - Xm);
      end loop;
   end Difference;

   --  Value and gradient at V; the gradient goes to Gr.
   procedure Eval (S : in out State; V : Vector; Gr : in out Vector;
                   Value : out Real);
   procedure Eval (S : in out State; V : Vector; Gr : in out Vector;
                   Value : out Real)
   is
      Ok : Boolean;
   begin
      if S.Fd = null then
         S.Grad (V, Gr, Value);
         return;
      end if;
      Value := S.Fd (V);
      Difference (S, V, Ok);
      if Ok then
         Gr := S.Gn;
      else
         Value := F.NaN;
      end if;
   end Eval;
