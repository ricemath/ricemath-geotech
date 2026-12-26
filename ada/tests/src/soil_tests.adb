with AUnit.Assertions;
with Ricemath_Geotech.Settings;
with Ricemath_Geotech.Soil;
with Soil_Dispatch;
with Test_Files; use Test_Files;

package body Soil_Tests is

   use AUnit.Assertions;
   use Ricemath_Geotech;

   Table : constant String := "../tests/data/soil.tsv";

   --  Compare the plain value, the value and the gradient of the _Propagate form, and the derivative
   --  with respect to the unit weight of water, with each reference line. The tolerances are those of
   --  tests/soil.rs: 1e-12 for a value and 1e-9 for a derivative.
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows  : constant Text_Vectors.Vector := Lines (Table);
      Count : Natural := 0;
   begin
      for R in 2 .. Natural (Rows.Length) loop
         declare
            Cols  : constant Text_Vectors.Vector := Split (Rows (R), ASCII.HT);
            Name  : constant String := Cols (1);
            X     : constant Real_Array := Numbers (Cols (2));
            Want  : constant Real := Real'Value (Cols (3));
            Grad  : constant Real_Array := Numbers (Cols (4));
            Zero  : constant Real_Array (X'Range) := [others => 0.0];
            Plain : constant Result := Soil_Dispatch.Plain (Name, X);
            P     : constant Uncertain_Result :=
              Soil_Dispatch.Propagated (Settings.Default, Name, X, Zero);
         begin
            Assert (Plain.Status = Ok, Name & ": status");
            Assert (Rel_Ok (Plain.Value, Want, 1.0E-12), Name & ": value" & Plain.Value'Image);
            Assert (P.Status = Ok and then P.Output.Value = Plain.Value, Name & ": propagate value");
            Assert (P.Output.Std_Dev = 0.0, Name & ": std_dev of exact inputs");
            for I in Grad'Range loop
               Assert (Rel_Ok (P.Gradient (I), Grad (I), 1.0E-9), Name & ": gradient" & I'Image);
            end loop;
            if Cols (5) /= "-" then
               declare
                  Water : Settings.Settings_Type := Settings.Default;
               begin
                  Water.Unit_Weight_Water.Std_Dev := 1.0;
                  Assert (Rel_Ok (Soil_Dispatch.Propagated (Water, Name, X, Zero).Output.Std_Dev,
                                  abs Real'Value (Cols (5)), 1.0E-9),
                          Name & ": derivative with respect to the unit weight of water");
               end;
            end if;
            Count := Count + 1;
         end;
      end loop;
      Assert (Count = Natural (Rows.Length) - 1, "every line of the table is replayed");
   end Replay;

   --  One invalid input for each function of the table: the first input is -1, the others are valid.
   procedure Invalid_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows : constant Text_Vectors.Vector := Lines (Table);
      Seen : Text_Vectors.Vector;
   begin
      for R in 2 .. Natural (Rows.Length) loop
         declare
            Cols : constant Text_Vectors.Vector := Split (Rows (R), ASCII.HT);
            Name : constant String := Cols (1);
            X    : Real_Array := Numbers (Cols (2));
         begin
            if not Seen.Contains (Name) then
               Seen.Append (Name);
               X (1) := -1.0;
               declare
                  Got  : constant Result := Soil_Dispatch.Plain (Name, X);
                  Zero : constant Real_Array (X'Range) := [others => 0.0];
                  Prop : constant Uncertain_Result :=
                    Soil_Dispatch.Propagated (Settings.Default, Name, X, Zero);
               begin
                  Assert (Got.Status = Out_Of_Range, Name & ": status");
                  Assert (Argument_Name (Got) = Soil_Dispatch.First_Argument (Name),
                          Name & ": argument " & Argument_Name (Got));
                  Assert (Prop.Status = Out_Of_Range and then Names.To_String (Prop.Argument) = Argument_Name (Got),
                          Name & ": _propagate argument");
               end;
            end if;
         end;
      end loop;
      Assert (Natural (Seen.Length) = 20, "twenty functions are in the table");
   end Invalid_Inputs;

   procedure Bad_Std_Dev (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant Uncertain_Result := Soil.Darcy_Velocity_U ((1.0E-5, -1.0), (0.5, 0.0));
   begin
      Assert (R.Status = Bad_Std_Dev and then Names.To_String (R.Argument) = "permeability",
              "negative standard deviation");
      Assert (Soil.Void_Ratio_From_Porosity_U ((0.5, 0.0)).Output.Value = 1.0, "the _u form gives the value");
   end Bad_Std_Dev;

   procedure Composites (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      W  : constant Soil.Unit_Weights_Result := Soil.Unit_Weights (2.7, 0.6, 0.5);
      Rd : constant Soil.Relative_Density_Result := Soil.Relative_Density (0.6, 0.9, 0.4);
      Rx : constant Soil.Relative_Density_Result := Soil.Relative_Density (1.0, 0.9, 0.4);
      St : constant Soil.Stress_Result :=
        Soil.Layered_Vertical_Stress ([2.0, 3.0], [18000.0, 20000.0], 2.0, 4.0);
      Se : constant Soil.Seepage_Result := Soil.Darcy_Seepage (1.0E-5, 0.5, 2.0, 0.5);
      Pm : constant Soil.Permeability_Result := Soil.Equivalent_Permeability ([1.0, 1.0], [1.0E-4, 1.0E-6]);
   begin
      Assert (W.Status = Ok and then abs (W.Buoyant - 10419.565625) < 1.0E-6, "unit_weights");
      Assert (Rel_Ok (Rd.Value, 0.6, 1.0E-12) and then not Rd.Outside_Limits, "relative_density");
      Assert (Rx.Outside_Limits, "relative_density outside the limits");
      Assert (St.Total = 76000.0 and then abs (St.Pore - 19613.3) < 1.0E-9, "layered_vertical_stress");
      Assert (Se.Velocity = 5.0E-6 and then Se.Seepage_Velocity = 1.0E-5, "darcy_seepage");
      Assert (abs (Pm.Along - 5.05E-5) < 1.0E-12 and then abs (Pm.Across - 2.0 / 1_010_000.0) < 1.0E-15,
              "equivalent_permeability");
      --  One invalid input for each function.
      Assert (Soil.Unit_Weights (-1.0, 0.6, 0.5).Status = Out_Of_Range
              and then Names.To_String (Soil.Unit_Weights (-1.0, 0.6, 0.5).Argument) = "specific_gravity",
              "unit_weights invalid");
      Assert (Names.To_String (Soil.Relative_Density (0.6, 0.4, 0.4).Argument) = "e_max",
              "relative_density invalid");
      Assert (Names.To_String (Soil.Layered_Vertical_Stress ([2.0], [1.0E4], 0.0, 9.0).Argument) = "z",
              "layered_vertical_stress invalid");
      Assert (Names.To_String (Soil.Darcy_Seepage (-1.0, 0.5, 2.0, 0.5).Argument) = "permeability",
              "darcy_seepage invalid");
      Assert (Names.To_String (Soil.Equivalent_Permeability ([1.0], [0.0]).Argument) = "permeability",
              "equivalent_permeability invalid");
      Assert (Names.To_String (Soil.Unit_Weights_U (Settings.Default, (2.7, 0.0), (-1.0, 0.0), (0.5, 0.0)).Argument)
              = "void_ratio", "unit_weights_u invalid");
      Assert (Soil.Darcy_Seepage_U ((1.0E-5, 0.0), (0.5, 0.0), (2.0, 0.0), (0.5, 0.0)).Status = Ok,
              "darcy_seepage_u");
   end Composites;

   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Replay'Access, "replay of tests/data/soil.tsv");
      Register_Routine (T, Invalid_Inputs'Access, "one invalid input for each function");
      Register_Routine (T, Bad_Std_Dev'Access, "bad standard deviation");
      Register_Routine (T, Composites'Access, "results with more than one number");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("soil");
   end Name;

end Soil_Tests;
