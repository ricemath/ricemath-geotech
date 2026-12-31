"""Generate the uncertainty guide examples from the soil oracle table."""

from __future__ import annotations

import argparse
import csv
from decimal import Decimal
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PAGE = ROOT / "docs/guide/numbers-with-an-uncertainty.md"


def render() -> str:
    """Render each language's plain and measured call with oracle-derived numbers."""
    with (ROOT / "tests/data/soil.tsv").open(encoding="utf-8") as handle:
        row = next(
            r
            for r in csv.DictReader(handle, delimiter="\t")
            if r["name"] == "effective_vertical_stress"
        )
    total, pore = map(Decimal, row["inputs"].split(";"))
    sd1, sd2 = total * Decimal(3) / 100, total * Decimal(4) / 100
    value = Decimal(row["value"])
    gradient = list(map(Decimal, row["gradient"].split(";")))
    sd = sum(
        ((g * s) ** 2 for g, s in zip(gradient, (sd1, sd2), strict=True)), Decimal(0)
    ).sqrt()
    tokens = {
        "T": f"{total:.1f}",
        "P": f"{pore:.1f}",
        "A": f"{sd1:.1f}",
        "B": f"{sd2:.1f}",
    }
    snippets = {
        "rust": """use ricemath_geotech::soil::{
    effective_vertical_stress, effective_vertical_stress_u,
};
use ricemath_geotech::uncertain::Measured;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let plain = effective_vertical_stress(@T@, @P@)?;
    let u = effective_vertical_stress_u(Measured::new(@T@, @A@)?, Measured::new(@P@, @B@)?)?;
    println!("{plain:.0} Pa");
    println!("{:.0} +/- {:.0} Pa", u.value, u.std_dev);
    Ok(())
}""",
        "python": """import pyrmathgeotech as g
plain = g.effective_vertical_stress(@T@, @P@)
u = g.effective_vertical_stress(g.Uncertain(@T@, @A@), g.Uncertain(@P@, @B@))
print(f"{plain:.0f} Pa")
print(f"{u.value:.0f} +/- {u.std_dev:.0f} Pa")""",
        "go": """package main
import (
    "fmt"
    g "github.com/ricemath/ricemath-geotech/go"
)
func main() {
    plain, err := g.EffectiveVerticalStress(@T@, @P@)
    if err != nil { panic(err) }
    total, err := g.NewMeasured(@T@, @A@)
    if err != nil { panic(err) }
    pore, err := g.NewMeasured(@P@, @B@)
    if err != nil { panic(err) }
    u, err := g.EffectiveVerticalStressU(total, pore)
    if err != nil { panic(err) }
    fmt.Printf("%.0f Pa\\n%.0f +/- %.0f Pa\\n", plain, u.Value, u.StdDev)
}""",
        "c": """#include "ricemath_geotech.h"
#include <stdio.h>
int main(void) {
    double plain;
    rm_geotech_uncertain u;
    rm_geotech_detail detail;
    if (rm_geotech_effective_vertical_stress(@T@, @P@, &plain, &detail)) return 1;
    if (rm_geotech_effective_vertical_stress_u((rm_geotech_measured){@T@, @A@},
        (rm_geotech_measured){@P@, @B@}, &u, &detail)) return 1;
    printf("%.0f Pa\\n%.0f +/- %.0f Pa\\n", plain, u.value, u.std_dev);
    return 0;
}""",
        "js": """import { load, effectiveVerticalStress } from "@ricemath/geotech";
await load();
const plain = effectiveVerticalStress(@T@, @P@);
const u = effectiveVerticalStress({value: @T@, stdDev: @A@}, {value: @P@, stdDev: @B@});
console.log(`${plain.toFixed(0)} Pa`);
console.log(`${u.value.toFixed(0)} +/- ${u.stdDev.toFixed(0)} Pa`);""",
        "perl": """use strict;
use warnings;
use Math::RiceMath::Geotech qw(effective_vertical_stress);
my $plain = effective_vertical_stress(@T@, @P@);
my $u = effective_vertical_stress(@T@, @P@, {std_dev => [@A@, @B@]});
printf "%.0f Pa\\n%.0f +/- %.0f Pa\\n", $plain, $u->value, $u->std_dev;""",
        "r": """library(ricemathgeotech)
plain <- effective_vertical_stress(@T@, @P@)
u <- effective_vertical_stress(@T@, @P@, std_dev = list(@A@, @B@))
cat(sprintf("%.0f Pa\\n%.0f +/- %.0f Pa\\n", plain, u$value, u$std_dev))""",
        "matlab": """plain = ricemath.geotech.effective_vertical_stress(@T@, @P@);
[v, u] = ricemath.geotech.effective_vertical_stress( ...
    ricemath.geotech.measured(@T@, @A@), ricemath.geotech.measured(@P@, @B@));
printf('%.0f Pa\\n%.0f +/- %.0f Pa\\n', plain, v, u.std_dev);""",
        "php": """<?php
require 'php/src/autoload.php';
use RiceMath\\Geotech\\Geotech;
use RiceMath\\Geotech\\Measured;
$plain = Geotech::effectiveVerticalStress(@T@, @P@);
$u = Geotech::effectiveVerticalStressU(new Measured(@T@, @A@),
            new Measured(@P@, @B@));
printf("%.0f Pa\\n%.0f +/- %.0f Pa\\n", $plain, $u->value, $u->stdDev);""",
        "java": """import com.ricemath.geotech.*;
public class Example {
    public static void main(String[] args) {
        double plain = Geotech.effectiveVerticalStress(@T@, @P@);
        Uncertain u = Geotech.effectiveVerticalStressU(new Measured(@T@, @A@),
            new Measured(@P@, @B@));
        System.out.printf(java.util.Locale.ROOT, "%.0f Pa%n%.0f +/- %.0f Pa%n",
            plain, u.value(), u.stdDev());
    }
}""",
        "kotlin": """import com.ricemath.geotech.kotlin.Geotech
import com.ricemath.geotech.Measured
fun main() {
    val plain = Geotech.effectiveVerticalStress(@T@, @P@)
    val u = Geotech.effectiveVerticalStressU(Measured(@T@, @A@), Measured(@P@, @B@))
    System.out.printf(java.util.Locale.ROOT, "%.0f Pa%n%.0f +/- %.0f Pa%n",
        plain, u.value(), u.stdDev())
}""",
        "swift": """import Foundation
import RiceMathGeotech
let plain = try Geotech.effectiveVerticalStress(totalStress: @T@, porePressure: @P@)
let u = try Geotech.effectiveVerticalStressU(
    totalStress: Measured(@T@, stdDev: @A@),
    porePressure: Measured(@P@, stdDev: @B@))
print(String(format: "%.0f Pa\\n%.0f +/- %.0f Pa", plain, u.value, u.stdDev))""",
        "csharp": """using System;
using System.Globalization;
using Ricemath.Geotech;
CultureInfo.CurrentCulture = CultureInfo.InvariantCulture;
double plain = Geotech.EffectiveVerticalStress(@T@, @P@);
Uncertain u = Geotech.EffectiveVerticalStressU(new Measured(@T@, @A@),
            new Measured(@P@, @B@));
Console.WriteLine($"{plain:F0} Pa");
Console.WriteLine($"{u.Value:F0} +/- {u.StdDev:F0} Pa");""",
        "vb": """Imports System
Imports System.Globalization
Imports Ricemath.Geotech
Module Example
    Sub Main()
        CultureInfo.CurrentCulture = CultureInfo.InvariantCulture
        Dim plain = Geotech.EffectiveVerticalStress(@T@, @P@)
        Dim u = Geotech.EffectiveVerticalStressU(New Measured(@T@, @A@), New Measured(@P@, @B@))
        Console.WriteLine($"{plain:F0} Pa")
        Console.WriteLine($"{u.Value:F0} +/- {u.StdDev:F0} Pa")
    End Sub
End Module""",
        "fortran": """program example
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_geotech
  implicit none
  real(c_double) :: plain
  type(uncertain) :: u
  call effective_vertical_stress(@T@_c_double, @P@_c_double, plain)
  call effective_vertical_stress(measured(@T@_c_double, @A@_c_double), &
      measured(@P@_c_double, @B@_c_double), u)
  print '(f0.0,a)', plain, ' Pa'
  print '(f0.0,a,f0.0,a)', u%value, ' +/- ', u%std_dev, ' Pa'
end program example""",
        "ada": """with Ada.Text_IO; use Ada.Text_IO;
with Ricemath_Geotech; use Ricemath_Geotech;
with Ricemath_Geotech.Soil;
procedure Example is
   package Number_IO is new Ada.Text_IO.Float_IO (Real);
   Plain : constant Result := Soil.Effective_Vertical_Stress (@T@, @P@);
   U : constant Uncertain_Result := Soil.Effective_Vertical_Stress_U ((@T@, @A@), (@P@, @B@));
begin
   if Plain.Status /= Ok or U.Status /= Ok then raise Program_Error; end if;
   Number_IO.Put (Plain.Value, Fore => 1, Aft => 0, Exp => 0); Put_Line (" Pa");
   Number_IO.Put (U.Output.Value, Fore => 1, Aft => 0, Exp => 0); Put (" +/- ");
   Number_IO.Put (U.Output.Std_Dev, Fore => 1, Aft => 0, Exp => 0); Put_Line (" Pa");
end Example;""",
        "cobol": """identification division.
program-id. example.
data division.
working-storage section.
copy "geotech-const.cpy".
copy "geotech-structs.cpy".
copy "geotech-args.cpy".
01 total-stress comp-2 value @T@.
01 pore-pressure comp-2 value @P@.
01 total-measured.
   02 total-value comp-2 value @T@.
   02 total-sd comp-2 value @A@.
01 pore-measured.
   02 pore-value comp-2 value @P@.
   02 pore-sd comp-2 value @B@.
01 shown pic Z(8)9.
01 shown-sd pic Z(8)9.
procedure division.
    call "rm_geotech_effective_vertical_stress" using
        by value total-stress pore-pressure by reference GT-OUT GT-DETAIL
        returning GT-STATUS
    end-call
    if GT-STATUS not = 0 move 1 to return-code goback end-if
    move GT-OUT to shown
    display function trim(shown) " Pa"
    call "rm_geotech_cobol_effective_vertical_stress_u" using
        by reference total-measured pore-measured GT-UNCERTAIN GT-DETAIL
        returning GT-STATUS
    end-call
    if GT-STATUS not = 0 move 1 to return-code goback end-if
    move GT-UNCERTAIN-VALUE to shown
    move GT-UNCERTAIN-STD-DEV to shown-sd
    display function trim(shown) " +/- " function trim(shown-sd) " Pa"
    goback.""",
        "excel": """=RICEMATH.GEOTECH.EFFECTIVE_VERTICAL_STRESS(@T@,@P@)
=RICEMATH.GEOTECH.EFFECTIVE_VERTICAL_STRESS_U(@T@,@P@,@A@,@B@)""",
        "xll": """=RICEMATH.GEOTECH.EFFECTIVE_VERTICAL_STRESS(@T@,@P@)
=RICEMATH.GEOTECH.EFFECTIVE_VERTICAL_STRESS_U(@T@,@A@,@P@,@B@)""",
    }
    output = f"{value:.0f} Pa\n{value:.0f} +/- {sd:.0f} Pa"
    rendered = []
    for kind, template in snippets.items():
        body = template
        for token, number in tokens.items():
            body = body.replace(f"@{token}@", number)
        result = output
        if kind == "ada":
            result = f"{value:.1f} Pa\n{value:.1f} +/- {sd:.1f} Pa"
        if kind == "fortran":
            result = f"{value:.0f}. Pa\n{value:.0f}. +/- {sd:.0f}. Pa"
        if kind in {"excel", "xll"}:
            result = f"{value:.0f}\n{value:.0f}\t{sd:.0f}\t" + (
                "0\t" if kind == "xll" else ""
            )
        label = {
            "js": "JavaScript",
            "c": "C",
            "xll": "Excel XLL",
            "excel": "Excel Office.js",
            "vb": "Visual Basic",
            "csharp": "C#",
        }.get(kind, kind.title())
        rendered.append(
            f"### {label}\n\n```{kind}\n{body}\n```\n```output\n{result.rstrip()}\n```\n"
        )
    return "\n".join(rendered)


def main() -> None:
    """Update or check the marked generated part of the guide."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    text = PAGE.read_text(encoding="utf-8")
    before, rest = text.split("<!-- uncertainty-examples -->\n")
    _, after = rest.split("<!-- /uncertainty-examples -->")
    generated = (
        before
        + "<!-- uncertainty-examples -->\n"
        + render()
        + "<!-- /uncertainty-examples -->"
        + after
    )
    if args.write:
        PAGE.write_text(generated, encoding="utf-8")
    elif generated != text:
        msg = "regenerate with tools/oracle/uncertainty_guide.py --write"
        raise SystemExit(msg)
    print("uncertainty guide: oracle examples current")


if __name__ == "__main__":
    main()
