# Task guides

Start with the task you want to do.
The calculation guides show Rust and Python; the uncertainty guide covers each package.

- [Numbers with an uncertainty](numbers-with-an-uncertainty.md).
- [Calculate effective stress](calculate-effective-stress.md).
- [Calculate seepage flow](calculate-seepage-flow.md).
- [Calculate shear strength](calculate-shear-strength.md).
- [Find the active earth pressure coefficient](find-active-earth-pressure.md).
- [Estimate consolidation settlement](estimate-consolidation-settlement.md).
- [Convert porosity to void ratio](convert-porosity-to-void-ratio.md).

## Which function do I need?

| Question or other name | Guide and function |
| --- | --- |
| What stress does the soil skeleton carry? Pore pressure correction? | [Effective stress](calculate-effective-stress.md): `effective_vertical_stress` |
| How much water flows through an area? Darcy discharge? | [Seepage flow](calculate-seepage-flow.md): `darcy_flow` |
| What shear stress can soil resist? Mohr-Coulomb strength? | [Shear strength](calculate-shear-strength.md): `mohr_coulomb_shear_strength` |
| What is Ka for a retaining wall? Rankine active pressure? | [Active coefficient](find-active-earth-pressure.md): `rankine_ka` |
| How far does a soil layer compress? Primary consolidation? | [Settlement](estimate-consolidation-settlement.md): `primary_consolidation_settlement` |
| How do I change pore volume fraction into e? | [Void ratio](convert-porosity-to-void-ratio.md): `void_ratio_from_porosity` |
| How do I use numbers with an uncertainty? | [Numbers with an uncertainty](numbers-with-an-uncertainty.md) |

See the [function list](../pages/functions.md) for other tasks.
The [settings page](../pages/settings.md) explains adjustable constants.
