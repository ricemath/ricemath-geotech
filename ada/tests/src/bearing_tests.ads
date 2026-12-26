with AUnit;
with AUnit.Test_Cases;

--  Replay of tests/data/bearing.tsv, invalid inputs and the table variant.
package Bearing_Tests is

   type Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Test);
   overriding function Name (T : Test) return AUnit.Message_String;

end Bearing_Tests;
