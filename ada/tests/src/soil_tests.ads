with AUnit;
with AUnit.Test_Cases;

--  Replay of tests/data/soil.tsv, invalid inputs and the results with more than one number.
package Soil_Tests is

   type Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Test);
   overriding function Name (T : Test) return AUnit.Message_String;

end Soil_Tests;
