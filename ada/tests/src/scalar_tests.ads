with AUnit;
with AUnit.Test_Cases;

--  Replay of tests/data/pile.tsv, slope.tsv and liquefaction.tsv, and one invalid input for each function.
package Scalar_Tests is

   type Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Test);
   overriding function Name (T : Test) return AUnit.Message_String;

end Scalar_Tests;
