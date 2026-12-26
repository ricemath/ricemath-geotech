with Ada.Numerics.Long_Elementary_Functions;
with AUnit.Assertions;
with Ricemath_Geotech.Slope.Slices;
with Test_Files; use Test_Files;

package body Slices_Tests is

   use AUnit.Assertions;
   use Ada.Numerics.Long_Elementary_Functions;
   use Ricemath_Geotech;
   use Ricemath_Geotech.Slope.Slices;

   Table : constant String := "../tests/data/slices.tsv";

   function To_Slices (V : Real_Array) return Slice_Array is
      Result : Slice_Array (1 .. V'Length / 6);
   begin
      for I in Result'Range loop
         declare
            B : constant Natural := V'First + (I - 1) * 6;
         begin
            Result (I) := (V (B), V (B + 1), V (B + 2), V (B + 3), V (B + 4), V (B + 5));
         end;
      end loop;
      return Result;
   end To_Slices;

   --  The tolerances of tests/slices.rs: 1e-9 for a value and 1e-8 of the largest derivative.
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows  : constant Text_Vectors.Vector := Lines (Table);
      Count : Natural := 0;
   begin
      for R in 2 .. Natural (Rows.Length) loop
         declare
            Cols : constant Text_Vectors.Vector := Split (Rows (R), ASCII.HT);
            Name : constant String := Cols (1);
            X    : constant Real_Array := Numbers (Cols (2));
            Want : constant Real := Real'Value (Cols (3));
         begin
            if Name = "circle_fellenius" or else Name = "circle_bishop" then
               declare
                  S    : Slice_Array (1 .. Natural (X (12)));
                  Item : Result;
               begin
                  Circle_Slices (X (1), X (2), X (3), X (4), X (5), X (6), X (7), X (8), X (9), X (10), X (11),
                                 S, Item);
                  Assert (Item.Status = Ok, Name & ": circle status");
                  if Name = "circle_fellenius" then
                     Assert (Rel_Ok (Fellenius_Slices (S).Value, Want, 1.0E-9), Name & ": value");
                  else
                     Assert (Rel_Ok (Bishop_Simplified_Slices (S, 100, 1.0E-13).Factor, Want, 1.0E-9),
                             Name & ": value");
                  end if;
               end;
            else
               declare
                  Grad : constant Real_Array := Numbers (Cols (4));
                  S    : constant Slice_Array := To_Slices (X);
                  Zero : constant Slice_Array (S'Range) := [others => <>];
                  G    : Slice_Array (S'Range);
                  Item : Slices_Uncertain_Result;
                  Scale : Real := 1.0E-300;
               begin
                  for V of Grad loop
                     Scale := Real'Max (Scale, abs V);
                  end loop;
                  if Name = "fellenius_slices" then
                     Assert (Rel_Ok (Fellenius_Slices (S).Value, Want, 1.0E-9), Name & ": value");
                     Fellenius_Slices_Propagate (S, Zero, G, Item);
                  else
                     declare
                        O : constant Bishop_Result := Bishop_Simplified_Slices (S, 100, 1.0E-13);
                     begin
                        Assert (O.Status = Ok and then O.Converged, Name & ": converged");
                        Assert (Rel_Ok (O.Factor, Want, 1.0E-9), Name & ": value");
                     end;
                     Bishop_Simplified_Slices_Propagate (S, Zero, 100, 1.0E-13, G, Item);
                  end if;
                  Assert (Item.Status = Ok, Name & ": propagate status");
                  Assert (Rel_Ok (Item.Output.Value, Want, 1.0E-9), Name & ": propagate value");
                  for I in S'Range loop
                     declare
                        A : constant Real_Array :=
                          [G (I).Weight, G (I).Width, G (I).Alpha, G (I).U, G (I).C, G (I).Phi];
                     begin
                        for K in A'Range loop
                           Assert (abs (A (K) - Grad ((I - 1) * 6 + K)) <= 1.0E-8 * Scale,
                                   Name & ": gradient" & I'Image & K'Image);
                        end loop;
                     end;
                  end loop;
               end;
            end if;
            Count := Count + 1;
         end;
      end loop;
      Assert (Count = Natural (Rows.Length) - 1, "every line of the table is replayed");
   end Replay;

   procedure Invalid_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Good : constant Slice := (100.0, 1.0, 0.4, 0.0, 0.0, 0.5);
      Bad  : constant Slice := (100.0, 0.0, 0.4, 0.0, 0.0, 0.5);
      Steep : constant Slice_Array := [(100.0, 1.0, -1.3, 0.0, 0.0, 0.2), (1000.0, 1.0, 0.5, 0.0, 0.0, 0.2)];
      Out4 : Slice_Array (1 .. 4);
      Item : Result;
      G    : Slice_Array (1 .. 1);
      U    : Slices_Uncertain_Result;
      Zero_1 : constant Slice_Array (1 .. 1) := [others => <>];
   begin
      Assert (Argument_Name (Fellenius_Slices ([Bad])) = "width", "fellenius_slices invalid");
      Assert (Fellenius_Slices ([Good]).Status = Ok, "fellenius_slices one slice");
      Assert (Rel_Ok (Fellenius_Slices ([Good]).Value, Tan (0.5) / Tan (0.4), 1.0E-9),
              "one slice gives tan(phi) / tan(alpha)");
      Assert (Bishop_Simplified_Slices ([Bad], 100, 1.0E-9).Status = Out_Of_Range
              and then Names.To_String (Bishop_Simplified_Slices ([Bad], 100, 1.0E-9).Argument) = "width",
              "bishop_simplified_slices invalid");
      Assert (Names.To_String (Bishop_Simplified_Slices ([Good], 0, 1.0E-9).Argument) = "max_iterations",
              "bishop max_iterations");
      Assert (Bishop_Simplified_Slices (Steep, 200, 1.0E-12).Low_M_A, "low m_a flag");
      Assert (not Bishop_Simplified_Slices (Steep, 1, 1.0E-300).Converged, "no convergence");
      Fellenius_Slices_Propagate ([Good], [(-1.0, 0.0, 0.0, 0.0, 0.0, 0.0)], G, U);
      Assert (U.Status = Bad_Std_Dev, "bad standard deviation");
      Assert (Fellenius_Slices_U ([Good], Zero_1).Status = Ok, "fellenius_slices_u");
      Assert (Bishop_Simplified_Slices_U ([Good], Zero_1, 100, 1.0E-12).Status = Ok,
              "bishop_simplified_slices_u");
      Circle_Slices (5.0, 0.6, 3.0, 9.0, 9.5, -1.0, 7.0, 18.0E3, 5.0E3, 0.5, 2.0, Out4, Item);
      Assert (Item.Status = Out_Of_Range and then Argument_Name (Item) = "ru", "circle_slices invalid");
      Circle_Slices (5.0, 0.6, 3.0, 30.0, 9.5, -1.0, 7.0, 18.0E3, 5.0E3, 0.5, 0.0, Out4, Item);
      Assert (Item.Status = Out_Of_Range, "circle above the ground");
   end Invalid_Inputs;

   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Replay'Access, "replay of tests/data/slices.tsv");
      Register_Routine (T, Invalid_Inputs'Access, "one invalid input for each function");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("slices");
   end Name;

end Slices_Tests;
