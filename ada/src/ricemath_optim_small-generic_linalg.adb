with Ricemath_Optim_Small.Generic_Floats;

package body Ricemath_Optim_Small.Generic_Linalg is
   package F is new Ricemath_Optim_Small.Generic_Floats (Real);
   OK : constant Status := (Ok => True);
   function Bad (Name, Reason : String) return Status
   is (Ok => False, Error => Types.Invalid (Name, Reason));
   --  A usize overflow of n * n cannot occur: n is a Natural.
   function Check_Matrix
     (Len : Natural; N : Natural; Name : String) return Status
   is (if N = 0
       then Bad ("n", "must be positive")
       elsif Long_Long_Integer (Len) < Long_Long_Integer (N) ** 2
       then Bad (Name, "must have at least n * n elements")
       else OK);
   function Check_Factor (L : Vector; N : Natural) return Status is
      S : constant Status := Check_Matrix (L'Length, N, "l");
   begin
      if not S.Ok then
         return S;
      end if;
      for I in 0 .. N - 1 loop
         if not (L (I * N + I) > 0.0) then
            return Bad ("l", "pivots must be positive");
         end if;
      end loop;
      return OK;
   end Check_Factor;
   procedure Cholesky_Factor
     (A : in out Vector; N : Natural; Result : out Status) is
   begin
      Result := Check_Matrix (A'Length, N, "a");
      if not Result.Ok then
         return;
      end if;
      for J in 0 .. N - 1 loop
         declare
            S : Real := A (J * N + J);
            D : Real;
         begin
            for K in 0 .. J - 1 loop
               S := S - A (J * N + K) * A (J * N + K);
            end loop;
            if not (S > 0.0) then
               Result :=
                 (Ok    => False,
                  Error => (Kind => Not_Positive_Definite, Column => J));
               return;
            end if;
            D := F.Sqrt (S);
            A (J * N + J) := D;
            for I in J + 1 .. N - 1 loop
               S := A (I * N + J);
               for K in 0 .. J - 1 loop
                  S := S - A (I * N + K) * A (J * N + K);
               end loop;
               A (I * N + J) := S / D;
            end loop;
         end;
      end loop;
   end Cholesky_Factor;
   --  Forward then backward substitution on B (Base .. Base + N - 1).
   procedure Solve (L : Vector; N : Natural; B : in out Vector; Base : Natural)
   is
      S : Real;
   begin
      for I in 0 .. N - 1 loop
         S := B (Base + I);
         for K in 0 .. I - 1 loop
            S := S - L (I * N + K) * B (Base + K);
         end loop;
         B (Base + I) := S / L (I * N + I);
      end loop;
      for I in reverse 0 .. N - 1 loop
         S := B (Base + I);
         for K in I + 1 .. N - 1 loop
            S := S - L (K * N + I) * B (Base + K);
         end loop;
         B (Base + I) := S / L (I * N + I);
      end loop;
   end Solve;
   procedure Cholesky_Solve
     (L : Vector; N : Natural; B : in out Vector; Result : out Status) is
   begin
      Result := Check_Matrix (L'Length, N, "l");
      if not Result.Ok then
         return;
      elsif B'Length < N then
         Result := Bad ("b", "must have at least n elements");
         return;
      end if;
      Solve (L, N, B, 0);
   end Cholesky_Solve;
   function Cholesky_Logdet (L : Vector; N : Natural) return Types.Result is
      S   : constant Status := Check_Factor (L, N);
      Sum : Real := 0.0;
   begin
      if not S.Ok then
         return (Ok => False, Error => S.Error);
      end if;
      for I in 0 .. N - 1 loop
         Sum := Sum + F.Log (L (I * N + I));
      end loop;
      return (Ok => True, Value => 2.0 * Sum);
   end Cholesky_Logdet;
   procedure Cholesky_Inverse
     (L : Vector; N : Natural; Out_M : in out Vector; Result : out Status)
   is
      T : Real;
   begin
      Result := Check_Factor (L, N);
      if Result.Ok then
         Result := Check_Matrix (Out_M'Length, N, "out");
      end if;
      if not Result.Ok then
         return;
      end if;
      for J in 0 .. N - 1 loop
         Out_M (J * N .. J * N + N - 1) := [others => 0.0];
         Out_M (J * N + J) := 1.0;
         Solve (L, N, Out_M, J * N);
      end loop;
      for I in 0 .. N - 1 loop
         for J in 0 .. I - 1 loop
            T := Out_M (I * N + J);
            Out_M (I * N + J) := Out_M (J * N + I);
            Out_M (J * N + I) := T;
         end loop;
      end loop;
   end Cholesky_Inverse;
   procedure Cholesky_Rank1_Update
     (L : in out Vector; N : Natural; V : in out Vector; Result : out Status)
   is
   begin
      Result := Check_Factor (L, N);
      if Result.Ok and then V'Length < N then
         Result := Bad ("v", "must have n finite elements");
      end if;
      for I in 0 .. N - 1 loop
         exit when not Result.Ok;
         if not F.Is_Finite (V (I)) then
            Result := Bad ("v", "must have n finite elements");
         end if;
      end loop;
      if not Result.Ok then
         return;
      end if;
      for K in 0 .. N - 1 loop
         if V (K) /= 0.0 then
            declare
               P : constant Real := L (K * N + K);
               R : constant Real := F.Hypot (P, V (K));
               C : constant Real := R / P;
               S : constant Real := V (K) / P;
               W : Real;
            begin
               L (K * N + K) := R;
               for I in K + 1 .. N - 1 loop
                  W := (L (I * N + K) + S * V (I)) / C;
                  L (I * N + K) := W;
                  V (I) := C * V (I) - S * W;
               end loop;
            end;
         end if;
      end loop;
   end Cholesky_Rank1_Update;
end Ricemath_Optim_Small.Generic_Linalg;
