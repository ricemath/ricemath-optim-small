with Ricemath_Optim_Small.Generic_Floats;

package body Ricemath_Optim_Small.Generic_Options is
   package F is new Ricemath_Optim_Small.Generic_Floats (Real);
   function Validate (O : Types.Options_Type) return Types.Result is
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
   end Validate;
end Ricemath_Optim_Small.Generic_Options;
