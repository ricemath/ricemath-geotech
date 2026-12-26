--  Forward-mode differentiation: a value and its exact partial derivatives with respect to up to
--  Max_Inputs inputs (the type D of src/wall.rs).
package Ricemath_Geotech.Dual is

   type Dual is record
      V : Real := 0.0;
      D : Gradient_Array := (others => 0.0);
   end record;

   function Const (X : Real) return Dual;
   --  Input number I with value X: its derivative with respect to itself is 1.
   function Var (X : Real; I : Positive) return Dual;

   function "+" (A, B : Dual) return Dual;
   function "-" (A, B : Dual) return Dual;
   function "*" (A, B : Dual) return Dual;
   function "/" (A, B : Dual) return Dual;
   function "-" (A : Dual) return Dual;
   function "+" (A : Dual; B : Real) return Dual;
   function "-" (A : Dual; B : Real) return Dual;
   function "*" (A : Dual; B : Real) return Dual;
   function "/" (A : Dual; B : Real) return Dual;
   function "-" (A : Real; B : Dual) return Dual;

   --  The functions give a value that is not finite (not an exception) outside their domain.
   function Sin (A : Dual) return Dual;
   function Cos (A : Dual) return Dual;
   function Sqrt (A : Dual) return Dual;
   function Atan (A : Dual) return Dual;
   function Abs_Of (A : Dual) return Dual;
   function Pow (A, P : Dual) return Dual;

end Ricemath_Geotech.Dual;
