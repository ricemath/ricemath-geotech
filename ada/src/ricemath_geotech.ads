with Ada.Strings.Bounded;

--  Geotechnical functions: an Ada 2022 port of the Rust crate ricemath-geotech.
--  Units are SI. A function gives a result record and raises no exception for a bad input.
package Ricemath_Geotech is

   subtype Real is Long_Float;

   --  The machine epsilon of Real.
   Machine_Epsilon : constant Real := Real'Model_Epsilon;

   package Names is new Ada.Strings.Bounded.Generic_Bounded_Length (Max => 64);

   --  Ok, or the kind of error. Out_Of_Range and Not_Finite are errors of the plain call.
   type Status_Kind is (Ok, Out_Of_Range, Not_Finite, Bad_Std_Dev, Bad_Correlation, Bad_Setting,
      Unavailable);

   --  The result of a plain call: the status, the name of the argument at fault and the value.
   type Result is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Value    : Real := 0.0;
   end record;

   function Reason (Status : Status_Kind) return String;
   --  One line that says what the status means.

   function Argument_Name (R : Result) return String is (Names.To_String (R.Argument));

   function Is_Finite (X : Real) return Boolean is (abs X <= Real'Last);

   type Real_Array is array (Positive range <>) of Real;
   type Matrix is array (Positive range <>, Positive range <>) of Real;

   --  A number with a standard deviation. An exact number has Std_Dev 0.
   type Measured is record
      Value   : Real := 0.0;
      Std_Dev : Real := 0.0;
   end record;

   function Exact (Value : Real) return Measured is (Value => Value, Std_Dev => 0.0);

   type Warning_Kind is (No_Warning, Near_Limit, Outside_Calibration);

   --  A value with its standard deviation and an optional warning.
   type Uncertain is record
      Value         : Real := 0.0;
      Std_Dev       : Real := 0.0;
      Warning       : Warning_Kind := No_Warning;
      Warning_Input : Names.Bounded_String := Names.Null_Bounded_String;
   end record;

   --  The shape of the footing for the Terzaghi shape factors of Table 5-5.
   type Terzaghi_Shape is (Continuous, Square, Circular);

   Max_Inputs : constant := 12;
   type Gradient_Array is array (1 .. Max_Inputs) of Real;

   --  The result of a _u or _propagate call. Gradient has one entry for each input.
   type Uncertain_Result is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Output   : Uncertain;
      Gradient : Gradient_Array := (others => 0.0);
   end record;

end Ricemath_Geotech;
