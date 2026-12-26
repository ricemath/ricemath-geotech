with Ada.Numerics;
with AUnit.Assertions;
with Ricemath_Geotech.Wall;
with Wall_Dispatch;
with Test_Files; use Test_Files;

package body Wall_Tests is

   use AUnit.Assertions;
   use Ricemath_Geotech;

   Table : constant String := "../tests/data/wall.tsv";

   --  The tolerances are those of tests/wall.rs: 1e-9 relative to the larger of the reference value and
   --  1e-12 for a value, and 1e-9 of the largest derivative for a derivative.
   function Value_Ok (Got, Want : Real) return Boolean is
     (abs (Got - Want) <= 1.0E-9 * Real'Max (abs Want, 1.0E-12));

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
            Plain : constant Result := Wall_Dispatch.Plain (Name, X);
            P     : constant Uncertain_Result := Wall_Dispatch.Propagated (Name, X, Zero);
            Scale : Real := 0.0;
         begin
            Assert (Plain.Status = Ok, Name & ": status " & Argument_Name (Plain));
            Assert (Value_Ok (Plain.Value, Want), Name & ": value" & Plain.Value'Image);
            Assert (P.Status = Ok and then P.Output.Value = Plain.Value, Name & ": propagate value");
            Assert (P.Output.Std_Dev = 0.0, Name & ": std_dev of exact inputs");
            for G of Grad loop
               Scale := Real'Max (Scale, abs G);
            end loop;
            for I in Grad'Range loop
               Assert (abs (P.Gradient (I) - Grad (I)) <= 1.0E-9 * Real'Max (Scale, 1.0E-300),
                       Name & ": gradient" & I'Image);
            end loop;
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
                  Got  : constant Result := Wall_Dispatch.Plain (Name, X);
                  Zero : constant Real_Array (X'Range) := [others => 0.0];
                  Prop : constant Uncertain_Result := Wall_Dispatch.Propagated (Name, X, Zero);
               begin
                  Assert (Got.Status = Out_Of_Range, Name & ": status");
                  Assert (Argument_Name (Got) = Wall_Dispatch.First_Argument (Name),
                          Name & ": argument " & Argument_Name (Got));
                  Assert (Prop.Status = Out_Of_Range and then Names.To_String (Prop.Argument) = Argument_Name (Got),
                          Name & ": _propagate argument");
               end;
            end if;
         end;
      end loop;
      Assert (Natural (Seen.Length) = 26, "the table has 26 names");
   end Invalid_Inputs;

   procedure Forms (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Bad : constant Uncertain_Result := Wall.Rankine_Ka_U ((0.5, -1.0), (0.0, 0.0));
      Ok1 : constant Uncertain_Result := Wall.Overturning_Safety_Factor_U ((300.0, 0.0), (100.0, 0.0));
      Cor : constant Matrix (1 .. 2, 1 .. 2) := [[1.0, 0.5], [0.5, 1.0]];
      Pc  : constant Uncertain_Result :=
        Wall.Overturning_Safety_Factor_Propagate ([300.0, 100.0], [30.0, 10.0], Cor);
      Pi  : constant Uncertain_Result :=
        Wall.Overturning_Safety_Factor_Propagate ([300.0, 100.0], [30.0, 10.0]);
      Wrong : constant Matrix (1 .. 2, 1 .. 2) := [[1.0, 0.5], [0.2, 1.0]];
   begin
      Assert (Bad.Status = Bad_Std_Dev and then Names.To_String (Bad.Argument) = "phi", "negative standard deviation");
      Assert (Ok1.Status = Ok and then Ok1.Output.Value = 3.0, "the _u form gives the value");
      Assert (Pc.Status = Ok and then Pi.Status = Ok and then abs (Pc.Output.Std_Dev - Pi.Output.Std_Dev) > 1.0E-6,
              "correlation changes the standard deviation");
      Assert (Wall.Overturning_Safety_Factor_Propagate ([300.0, 100.0], [30.0, 10.0], Wrong).Status = Bad_Correlation,
              "a matrix that is not symmetric");
   end Forms;

   procedure Composites (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Phi : constant Real := 30.0 * Ada.Numerics.Pi / 180.0;
      Rk  : constant Wall.Coefficients_Result := Wall.Rankine_Coefficients (Phi, 0.0);
      Ck  : constant Wall.Coefficients_Result := Wall.Coulomb_Coefficients (Phi, 0.0, 0.0, 0.0);
      Lf  : constant Wall.Lateral_Force_Result :=
        Wall.Rankine_Lateral_Force (1.0 / 3.0, 18_000.0, 5.0, 10_000.0, 0.0, True);
      Forces : constant Wall.Wall_Force_Array :=
        [(Vertical => 200_000.0, Horizontal => 0.0, Arm_X => 1.5, Arm_Y => 0.0),
         (Vertical => 0.0, Horizontal => 50_000.0, Arm_X => 0.0, Arm_Y => 1.5)];
      St : constant Wall.Stability_Result := Wall.Retaining_Wall_Stability (Forces, 3.0, 0.4, 0.0, 0.0);
      Lu : constant Uncertain_Result :=
        Wall.Rankine_Lateral_Force_U (Wall.Force_Kept, True, (1.0 / 3.0, 0.0), (18_000.0, 0.0), (5.0, 0.0),
                                      (0.0, 0.0), (0.0, 0.0));
   begin
      Assert (Rk.Status = Ok and then Value_Ok (Rk.Ka, 1.0 / 3.0) and then Value_Ok (Rk.Kp, 3.0),
              "rankine_coefficients");
      Assert (Ck.Status = Ok and then Value_Ok (Ck.Ka, 1.0 / 3.0) and then Value_Ok (Ck.Kp, 3.0),
              "coulomb_coefficients");
      Assert (Lf.Status = Ok and then Lf.Has_Arm_Kept and then Lf.Has_Arm_Cut
              and then abs (Lf.Force_Cut - 28376.0) < 1.0 and then Lf.Force_Kept > 0.0, "rankine_lateral_force");
      Assert (St.Status = Ok and then Value_Ok (St.Overturning, 4.0)
              and then Value_Ok (St.Resisting_Moment, 300_000.0) and then Value_Ok (St.Overturning_Moment, 75_000.0),
              "retaining_wall_stability");
      Assert (Lu.Status = Ok and then Value_Ok (Lu.Output.Value, 75_000.0), "rankine_lateral_force_u");
      --  One invalid input for each function.
      Assert (Names.To_String (Wall.Rankine_Coefficients (-1.0, 0.0).Argument) = "phi",
              "rankine_coefficients invalid");
      Assert (Names.To_String (Wall.Coulomb_Coefficients (-1.0, 0.0, 0.0, 0.0).Argument) = "phi",
              "coulomb_coefficients invalid");
      Assert (Wall.Rankine_Lateral_Force (-1.0, 18_000.0, 5.0, 0.0, 0.0, True).Status = Out_Of_Range
              and then Names.To_String (Wall.Rankine_Lateral_Force (-1.0, 18_000.0, 5.0, 0.0, 0.0, True).Argument)
                = "k", "rankine_lateral_force invalid");
      Assert (Names.To_String (Wall.Rankine_Lateral_Force_U
                (Wall.Force_Kept, True, (-1.0, 0.0), (18_000.0, 0.0), (5.0, 0.0), (0.0, 0.0), (0.0, 0.0)).Argument)
              = "k", "rankine_lateral_force_u invalid");
      Assert (Names.To_String (Wall.Retaining_Wall_Stability ([], 3.0, 0.4, 0.0, 0.0).Argument) = "forces",
              "retaining_wall_stability invalid");
      Assert (Names.To_String (Wall.Retaining_Wall_Stability (Forces, -1.0, 0.4, 0.0, 0.0).Argument) = "b",
              "retaining_wall_stability invalid width");
   end Composites;

   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Replay'Access, "replay of tests/data/wall.tsv");
      Register_Routine (T, Invalid_Inputs'Access, "one invalid input for each function");
      Register_Routine (T, Forms'Access, "the _u and _propagate forms");
      Register_Routine (T, Composites'Access, "results with more than one number");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("wall");
   end Name;

end Wall_Tests;
