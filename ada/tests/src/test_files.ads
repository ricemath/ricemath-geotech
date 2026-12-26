with Ada.Containers.Indefinite_Vectors;
with Ricemath_Geotech; use Ricemath_Geotech;

--  Reading the reference tables in place.
package Test_Files is

   package Text_Vectors is new Ada.Containers.Indefinite_Vectors (Positive, String);

   --  The lines of a text file. Fails the test when the file is missing.
   function Lines (Path : String) return Text_Vectors.Vector;
   function Split (Text : String; Separator : Character) return Text_Vectors.Vector;
   function Numbers (Text : String) return Real_Array;
   function Rel_Ok (Got, Want, Tol : Real) return Boolean;

end Test_Files;
