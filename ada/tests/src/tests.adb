with Ada.Command_Line;
with AUnit;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with Bearing_Tests;
with Coverage_Tests;
with Language_Gaps_Tests;
with Scalar_Tests;
with Slices_Tests;
with Settlement_Tests;
with Soil_Tests;
with Wall_Tests;

--  The test program: it ends with a failed exit status when one test fails.
procedure Tests is
   use type AUnit.Status;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite := new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (new Soil_Tests.Test);
      S.Add_Test (new Scalar_Tests.Test);
      S.Add_Test (new Slices_Tests.Test);
      S.Add_Test (new Bearing_Tests.Test);
      S.Add_Test (new Wall_Tests.Test);
      S.Add_Test (new Settlement_Tests.Test);
      S.Add_Test (new Coverage_Tests.Test);
      S.Add_Test (new Language_Gaps_Tests.Test);
      return S;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Tests;
