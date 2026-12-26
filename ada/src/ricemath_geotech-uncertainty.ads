with Ada.Numerics;
with Ricemath_Geotech.Settings;

--  Shared checks and the propagation of standard deviations (spec/uncertainty.md).
package Ricemath_Geotech.Uncertainty is

   --  The value of a function, its partial derivatives and the derivative with respect to the unit
   --  weight of water. Status is not Ok when the input is bad.
   type Eval is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Value    : Real := 0.0;
      Grad     : Gradient_Array := (others => 0.0);
      D_Gw     : Real := 0.0;
      D_Local  : Real := 0.0;  --  derivative with respect to the local shear fraction
      --  A seam: the formula changes where Seam_G is 0 (used by the module settlement).
      Grad_Unavailable : Boolean := False;  --  a derivative is infinite
      Has_Seam      : Boolean := False;
      Seam_G        : Real := 0.0;
      Seam_G_Grad   : Gradient_Array := (others => 0.0);
      Seam_Alt_Grad : Gradient_Array := (others => 0.0);
      Seam_Step     : Real := 0.0;
      Seam_Input    : Names.Bounded_String := Names.Null_Bounded_String;
   end record;

   type Eval_Function is access function
     (S : Settings.Settings_Type; V : Real_Array) return Eval;

   type Limit is record
      Lo, Hi : Real;
   end record;
   type Limit_Array is array (Positive range <>) of Limit;

   Any  : constant Limit := (Real'First, Real'Last);
   Pos  : constant Limit := (0.0, Real'Last);
   Unit : constant Limit := (0.0, 1.0);
   Friction : constant Limit := (0.0, Ada.Numerics.Pi / 2.0);
   Gs_Limit : constant Limit := (1.0, Real'Last);

   --  Checks. Each gives False for NaN.
   function At_Least (X, Lo : Real) return Boolean is (Is_Finite (X) and then X >= Lo);
   function Above (X, Lo : Real) return Boolean is (Is_Finite (X) and then X > Lo);

   function Within (X, Lo, Hi : Real) return Boolean is (Is_Finite (X) and then X >= Lo and then X <= Hi);

   --  A gradient from the first partial derivatives; the others are 0.
   function To_Gradient (G : Real_Array) return Gradient_Array;

   --  Plain result of an evaluation.
   function To_Result (E : Eval) return Result is (Status => E.Status, Argument => E.Argument, Value => E.Value);

   function Fail (Argument : String) return Eval;
   function Done (Value : Real; Grad : Gradient_Array; D_Gw : Real := 0.0) return Eval;

   --  Propagation of independent inputs, or of inputs with a correlation matrix.
   --  Names is the list of the argument names, separated by commas.
   function Propagate
     (S       : Settings.Settings_Type;
      Values  : Real_Array;
      Std_Dev : Real_Array;
      Names   : String;
      Limits  : Limit_Array;
      F       : Eval_Function) return Uncertain_Result;

   function Propagate
     (S           : Settings.Settings_Type;
      Values      : Real_Array;
      Std_Dev     : Real_Array;
      Correlation : Matrix;
      Names       : String;
      Limits      : Limit_Array;
      F           : Eval_Function) return Uncertain_Result;

   --  Is the matrix a correlation matrix (diagonal 1, symmetric, positive semidefinite)?
   function Valid_Correlation (R : Matrix) return Boolean;

end Ricemath_Geotech.Uncertainty;
