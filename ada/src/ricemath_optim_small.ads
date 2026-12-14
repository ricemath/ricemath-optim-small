with Ricemath_Optim_Status;
with Ricemath_Optim_Special;

--  IEEE constants and error formatting use floating-point operations.

generic
   type Real is digits <>;
package Ricemath_Optim_Small with SPARK_Mode => Off is
   Version               : constant String := Ricemath_Optim_Status.Version;
   subtype Index is Ricemath_Optim_Status.Index;
   subtype Count is Ricemath_Optim_Status.Count;
   subtype Error_Kind is Ricemath_Optim_Status.Error_Kind;
   Invalid_Input         : constant Error_Kind :=
     Ricemath_Optim_Status.Invalid_Input;
   Non_Finite_Value      : constant Error_Kind :=
     Ricemath_Optim_Status.Non_Finite_Value;
   Iteration_Limit       : constant Error_Kind :=
     Ricemath_Optim_Status.Iteration_Limit;
   Not_Positive_Definite : constant Error_Kind :=
     Ricemath_Optim_Status.Not_Positive_Definite;
   subtype Stop is Ricemath_Optim_Status.Stop;
   Tolerance             : constant Stop := Ricemath_Optim_Status.Tolerance;
   Gradient              : constant Stop := Ricemath_Optim_Status.Gradient;
   Small_Step            : constant Stop := Ricemath_Optim_Status.Small_Step;
   No_Progress           : constant Stop := Ricemath_Optim_Status.No_Progress;

   Zero            : constant Real := 0.0;
   One             : constant Real := 1.0;
   Two             : constant Real := 2.0;
   Half            : constant Real := 0.5;
   Epsilon         : constant Real := 2.0**(1 - Real'Machine_Mantissa);
   Max             : constant Real := Real'Last;
   Min_Positive    : constant Real := 2.0**(Real'Machine_Emin - 1);
   Mantissa_Digits : constant Natural := Real'Machine_Mantissa;
   NaN             : constant Real;
   Infinity        : constant Real;

   type Error
     (Kind          : Error_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      case Kind is
         when Invalid_Input =>
            Name   : String (1 .. Name_Length);
            Reason : String (1 .. Reason_Length);

         when Non_Finite_Value =>
            Evaluations : Count;

         when Iteration_Limit =>
            X, Value                      : Real;
            Iterations, Limit_Evaluations : Count;

         when Not_Positive_Definite =>
            Column : Index;
      end case;
   end record;
   function Display (Item : Error) return String;

   type Interval is array (1 .. 2) of Real;
   type Scalar is record
      X, Value                : Real;
      Bracket                 : Interval;
      Iterations, Evaluations : Count;
      Reason                  : Stop;
   end record;
   type Bracket is record
      A, B, C, Fa, Fb, Fc : Real;
      Evaluations         : Count;
   end record;
   type Minimum is record
      Value                              : Real;
      Iterations, Evaluations, Jacobians : Count;
      Reason                             : Stop;
   end record;
   --  These are sqrt(EPSILON), rounded once from binary64.
   Root_Epsilon_64 : constant Long_Float :=
     (if Real'Machine_Mantissa = 24
      then 0.000_345_266_977_092_251_2
      else 0.000_000_014_901_161_193_847_656);
   type Options is record
      Xtol_Abs, Xtol_Rel : Real := Real (Root_Epsilon_64);
      Ftol_Abs, Ftol_Rel : Real := Epsilon;
      Gtol               : Real := Zero;
      Max_Iter           : Count := 10_000;
      Max_Evals          : Count := 100_000;
   end record;
private
   function Special is new Ricemath_Optim_Special (Real);
   NaN      : constant Real := Special (True);
   Infinity : constant Real := Special (False);
end Ricemath_Optim_Small;
