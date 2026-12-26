with Ada.Text_IO;

package body Test_Files is

   function Lines (Path : String) return Text_Vectors.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Text_Vectors.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Lines;

   function Split (Text : String; Separator : Character) return Text_Vectors.Vector is
      Result : Text_Vectors.Vector;
      First  : Positive := Text'First;
   begin
      for P in Text'Range loop
         if Text (P) = Separator then
            Result.Append (Text (First .. P - 1));
            First := P + 1;
         end if;
      end loop;
      Result.Append (Text (First .. Text'Last));
      return Result;
   end Split;

   function Numbers (Text : String) return Real_Array is
      Parts  : constant Text_Vectors.Vector := Split (Text, ';');
      Result : Real_Array (1 .. Natural (Parts.Length));
   begin
      for I in Result'Range loop
         Result (I) := Real'Value (Parts (I));
      end loop;
      return Result;
   end Numbers;

   function Rel_Ok (Got, Want, Tol : Real) return Boolean is
     (abs (Got - Want) <= Tol * Real'Max (abs Want, 1.0E-300) or else (Got = 0.0 and then Want = 0.0));

end Test_Files;
