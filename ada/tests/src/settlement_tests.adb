with Ada.Numerics;
with AUnit.Assertions;
with Ricemath_Geotech.Settlement;
with Settlement_Dispatch;
with Test_Files; use Test_Files;

package body Settlement_Tests is

   use AUnit.Assertions;
   use Ricemath_Geotech;

   Table : constant String := "../tests/data/settlement.tsv";

   --  The tolerances of tests/settlement.rs for each function: a value, then a derivative.
   function Value_Tol (Name : String) return Real is
     (if Name = "circular_load_stress_at" then 1.0E-9
      elsif Name = "rectangular_load_stress" then 1.0E-11
      elsif Name = "degree_of_consolidation" then 1.0E-13
      elsif Name = "degree_of_consolidation_at_depth" then 1.0E-11
      else 1.0E-12);

   function Grad_Tol (Name : String) return Real is
     (if Name = "circular_load_stress_at" then 1.0E-7
      elsif Name = "rectangular_load_stress" then 1.0E-8
      else 1.0E-9);

   --  Compare the plain value, and the value and the gradient of the _Propagate form and the _U form,
   --  with each line of the table.
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows  : constant Text_Vectors.Vector := Lines (Table);
      Count : Natural := 0;
   begin
      for R in 2 .. Natural (Rows.Length) loop
         declare
            Cols : constant Text_Vectors.Vector := Split (Rows (R), ASCII.HT);
            Name : constant String := Cols (1);
         begin
            if Name /= "hand_error" then
               declare
                  X     : constant Real_Array := Numbers (Cols (2));
                  Want  : constant Real := Real'Value (Cols (3));
                  Grad  : constant Real_Array := Numbers (Cols (4));
                  Zero  : constant Real_Array (X'Range) := [others => 0.0];
                  Plain : constant Result := Settlement_Dispatch.Plain (Name, X);
                  P     : constant Uncertain_Result := Settlement_Dispatch.Propagated (Name, X, Zero);
                  U     : constant Uncertain_Result := Settlement_Dispatch.Measured_Form (Name, X, Zero);
               begin
                  Assert (Plain.Status = Ok, Name & ": status");
                  Assert (Rel_Ok (Plain.Value, Want, Value_Tol (Name)), Name & ": value" & Plain.Value'Image);
                  Assert (P.Status = Ok and then P.Output.Value = Plain.Value, Name & ": propagate value");
                  Assert (P.Output.Std_Dev = 0.0, Name & ": std_dev of exact inputs");
                  Assert (U.Status = Ok and then U.Output.Value = Plain.Value, Name & ": _u value");
                  for I in Grad'Range loop
                     Assert (Rel_Ok (P.Gradient (I), Grad (I), Grad_Tol (Name))
                             or else abs (P.Gradient (I) - Grad (I)) < 1.0E-13,
                             Name & ": gradient" & I'Image & P.Gradient (I)'Image);
                  end loop;
                  Count := Count + 1;
               end;
            end if;
         end;
      end loop;
      Assert (Count >= 16 * 2 - 3, "the lines of the table are replayed");
   end Replay;

   --  One invalid input for each function: the input at Index of a valid line of the table is -1.
   procedure Invalid_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      type Case_Record is record
         Name  : access constant String;
         From  : access constant String;
         Index : Positive;
         Arg   : access constant String;
      end record;
      function C (Name, From : String; Index : Positive; Arg : String) return Case_Record is
        ((new String'(Name), new String'(From), Index, new String'(Arg)));
      Cases : constant array (Positive range <>) of Case_Record :=
        [C ("point_load_stress", "point_load_stress", 3, "z"),
         C ("line_load_stress", "line_load_stress", 3, "z"),
         C ("strip_load_stress", "strip_load_stress", 3, "z"),
         C ("circular_load_stress", "circular_load_stress", 2, "z"),
         C ("circular_load_stress_at", "circular_load_stress_at", 2, "z"),
         C ("rectangular_corner_stress", "rectangular_corner_stress", 2, "b"),
         C ("rectangular_load_stress", "rectangular_load_stress", 2, "b"),
         C ("primary_consolidation_settlement", "primary_consolidation_settlement", 1, "h"),
         C ("consolidation_time_factor", "consolidation_time_factor", 1, "cv"),
         C ("degree_of_consolidation", "degree_of_consolidation", 1, "tv"),
         C ("time_factor_from_degree", "time_factor_from_degree", 1, "u"),
         C ("degree_of_consolidation_at_depth", "degree_of_consolidation_at_depth", 1, "z_over_h"),
         C ("degree_of_consolidation_hand", "degree_of_consolidation_hand", 1, "tv"),
         C ("immediate_elastic_settlement", "immediate_elastic_settlement", 2, "b"),
         C ("corner_influence_factor", "corner_influence_factor", 1, "l_over_b"),
         C ("centre_influence_factor", "corner_influence_factor", 1, "l_over_b"),
         C ("secondary_compression_settlement", "secondary_compression_settlement", 1, "c_alpha")];
      Rows : constant Text_Vectors.Vector := Lines (Table);
   begin
      for K of Cases loop
         declare
            Found : Boolean := False;
         begin
            for R in 2 .. Natural (Rows.Length) loop
               declare
                  Cols : constant Text_Vectors.Vector := Split (Rows (R), ASCII.HT);
               begin
                  if not Found and then Cols (1) = K.From.all then
                     Found := True;
                     declare
                        Good : constant Real_Array := Numbers (Cols (2));
                        Bad  : Real_Array := Good;
                        Zero : constant Real_Array (Good'Range) := [others => 0.0];
                     begin
                        Bad (K.Index) := -1.0;
                        declare
                           Got : constant Result := Settlement_Dispatch.Plain (K.Name.all, Bad);
                           P   : constant Uncertain_Result :=
                             Settlement_Dispatch.Propagated (K.Name.all, Bad, Zero);
                           U   : constant Uncertain_Result :=
                             Settlement_Dispatch.Measured_Form (K.Name.all, Bad, Zero);
                        begin
                           Assert (Got.Status = Out_Of_Range, K.Name.all & ": status");
                           Assert (Argument_Name (Got) = K.Arg.all, K.Name.all & ": argument " & Argument_Name (Got));
                           Assert (P.Status = Out_Of_Range and then Names.To_String (P.Argument) = K.Arg.all,
                                   K.Name.all & ": _propagate argument");
                           Assert (U.Status = Out_Of_Range and then Names.To_String (U.Argument) = K.Arg.all,
                                   K.Name.all & ": _u argument");
                        end;
                     end;
                  end if;
               end;
            end loop;
            Assert (Found, K.Name.all & ": a line is in the table");
         end;
      end loop;
      Assert (Cases'Length = 17, "seventeen functions");
   end Invalid_Inputs;

   procedure Special (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ricemath_Geotech.Settlement;
      Corner : constant Result := Corner_Influence_Factor (1.0);
      Centre : constant Result := Centre_Influence_Factor (1.0);
      Zero   : constant Uncertain_Result := Degree_Of_Consolidation_Propagate ([0.0], [0.0]);
      Seam   : constant Real := 9.0 / 25.0 * Ada.Numerics.Pi / 4.0;
      Near   : constant Uncertain_Result := Degree_Of_Consolidation_Hand_Propagate ([Seam], [1.0E-3]);
      Bad_Sd : constant Uncertain_Result := Degree_Of_Consolidation_U ((1.0, -1.0));
      Bad_R  : constant Uncertain_Result :=
        Consolidation_Time_Factor_Propagate ([1.0, 1.0, 1.0], [0.0, 0.0, 0.0], [(1.0, 2.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)]);
      Dc     : constant Result := Degree_Of_Consolidation (0.0);
      Dd     : constant Result := Degree_Of_Consolidation (100.0);
   begin
      Assert (Corner.Status = Ok and then Rel_Ok (Centre.Value, 2.0 * Corner.Value, 1.0E-15), "centre is twice the corner");
      Assert (Rel_Ok (Centre.Value, 2.0 * 0.561099852339, 1.0E-9), "centre influence factor of a square");
      Assert (Zero.Status = Unavailable, "the slope of degree_of_consolidation at 0 is not available");
      Assert (Dc.Status = Ok and then Dc.Value = 0.0 and then Dd.Value = 1.0, "degree of consolidation limits");
      Assert (Near.Status = Unavailable or else Near.Output.Warning = Near_Limit,
              "inside two standard deviations of the seam of the hand form");
      Assert (Bad_Sd.Status = Bad_Std_Dev and then Names.To_String (Bad_Sd.Argument) = "tv", "bad standard deviation");
      Assert (Bad_R.Status = Bad_Correlation, "bad correlation");
      Assert (Primary_Consolidation_Settlement_U ((3.0, 0.0), (0.9, 0.0), (0.3, 0.0), (0.05, 0.0), (60.0E3, 0.0),
                                                  (30.0E3, 3.0E3), (80.0E3, 8.0E3)).Status /= Out_Of_Range,
              "primary consolidation with a seam");
   end Special;

   procedure Hand_Error (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows  : constant Text_Vectors.Vector := Lines (Table);
      Want  : Real := -1.0;
      Worst : Real := 0.0;
   begin
      for R in 2 .. Natural (Rows.Length) loop
         declare
            Cols : constant Text_Vectors.Vector := Split (Rows (R), ASCII.HT);
         begin
            if Cols (1) = "hand_error" then
               Want := Real'Value (Cols (3));
            end if;
         end;
      end loop;
      Assert (Want > 0.0, "hand_error is in the table");
      for I in 1 .. 3999 loop
         declare
            Tv : constant Real := Real (I) / 1000.0;
         begin
            Worst := Real'Max (Worst, abs (Settlement.Degree_Of_Consolidation_Hand (Tv).Value
                                           - Settlement.Degree_Of_Consolidation (Tv).Value));
         end;
      end loop;
      Assert (Worst <= Want * 1.0001 + 1.0E-12, "hand form error" & Worst'Image);
      Assert (Worst < 0.01, "hand form error is below 0.01");
   end Hand_Error;

   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Replay'Access, "replay of tests/data/settlement.tsv");
      Register_Routine (T, Invalid_Inputs'Access, "one invalid input for each function");
      Register_Routine (T, Special'Access, "seams, limits and bad inputs of the forms");
      Register_Routine (T, Hand_Error'Access, "the error of the hand form");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("settlement");
   end Name;

end Settlement_Tests;
