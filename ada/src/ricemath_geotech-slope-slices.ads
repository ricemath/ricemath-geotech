--  The method of slices (src/slope.rs): Fellenius, simplified Bishop and a slice builder for a circle.
--  Units: weight in N per m of width, width in m, alpha and phi in rad, u (pore pressure) and c in Pa.
--  alpha is the angle of the base of the slice, positive when the base falls in the direction of the slide.
package Ricemath_Geotech.Slope.Slices is

   type Slice is record
      Weight : Real := 0.0;
      Width  : Real := 0.0;
      Alpha  : Real := 0.0;
      U      : Real := 0.0;
      C      : Real := 0.0;
      Phi    : Real := 0.0;
   end record;

   type Slice_Array is array (Positive range <>) of Slice;

   --  The result of a call with a standard deviation: a value, its standard deviation and the warning.
   type Slices_Uncertain_Result is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Output   : Uncertain;
   end record;

   type Bishop_Result is record
      Status     : Status_Kind := Ok;
      Argument   : Names.Bounded_String := Names.Null_Bounded_String;
      Factor     : Real := 0.0;
      Iterations : Natural := 0;
      Converged  : Boolean := False;
      Low_M_A    : Boolean := False;
   end record;

   --  fellenius_slices: the factor of safety of the ordinary method of slices.
   function Fellenius_Slices (Slices : Slice_Array) return Result;
   function Fellenius_Slices_U (Slices, Std_Devs : Slice_Array) return Slices_Uncertain_Result;
   --  Gradient gets the partial derivatives of the factor for each value of each slice.
   procedure Fellenius_Slices_Propagate
     (Slices, Std_Devs : Slice_Array; Gradient : out Slice_Array; Item : out Slices_Uncertain_Result);

   --  bishop_simplified_slices: the factor of safety of the simplified Bishop method, by iteration.
   function Bishop_Simplified_Slices (Slices : Slice_Array; Max_Iterations : Natural; Tolerance : Real)
     return Bishop_Result;
   function Bishop_Simplified_Slices_U
     (Slices, Std_Devs : Slice_Array; Max_Iterations : Natural; Tolerance : Real)
      return Slices_Uncertain_Result;
   procedure Bishop_Simplified_Slices_Propagate
     (Slices, Std_Devs : Slice_Array; Max_Iterations : Natural; Tolerance : Real;
      Gradient : out Slice_Array; Item : out Slices_Uncertain_Result);

   --  circle_slices: fills Slices (its length is the number of slices) for a slope of height Height and
   --  angle Beta, a circle with centre (Xc, Yc) and radius Radius, between X_Left and X_Right, a soil
   --  with unit weight Gamma, cohesion C, friction angle Phi and pore pressure ratio Ru.
   procedure Circle_Slices
     (Height, Beta, Xc, Yc, Radius, X_Left, X_Right, Gamma, C, Phi, Ru : Real;
      Slices : in out Slice_Array; Item : out Result);

end Ricemath_Geotech.Slope.Slices;
