// Type check (tsc, strict): the calls give the types of index.d.ts. Not run.
import { GeotechError, Settings, load, init, unitWeightSaturated, terzaghiBearingCapacity, mohrCoulombShearStrengthBatch } from "../index.js";
import type { Uncertain } from "../index.js";

const plain: number = unitWeightSaturated({ specific_gravity: 2.7, void_ratio: 0.6 });
const same: number = unitWeightSaturated(2.7, 0.6);
const u: Uncertain = unitWeightSaturated({ specific_gravity: { value: 2.7, stdDev: 0.02 }, void_ratio: 0.6 });
const s = new Settings().set("unit_weight_water", 9806.65, 0);
const withSettings: number = unitWeightSaturated({ specific_gravity: 2.7, void_ratio: 0.6, settings: s });
const q: number = terzaghiBearingCapacity({ c: 1, q: 0, gamma: 18, b: 2, phi: 0.5, shape: 1, local_shear: 0 }).q_ult;
const batch: Float64Array = mohrCoulombShearStrengthBatch({ cohesion: [1], effective_stress: [2], friction_angle: [0.5] });
s.setFraction("local_shear_fraction", 2n, 3n);
const count: number = Settings.infoCount();
const info: import("../index.js").SettingInfo = Settings.info(count - 1);
const exact: boolean = info.exact;
// @ts-expect-error fractions require bigint arguments
s.setFraction("local_shear_fraction", 2, 3);
const fp: bigint = s.fingerprint();
const m: { value: number; stdDev: number } = s.get("unit_weight_water");
const yaml: string = s.yaml();
// @ts-expect-error a string is not a number
unitWeightSaturated({ specific_gravity: "2.7", void_ratio: 0.6 });
// @ts-expect-error an unknown key
unitWeightSaturated({ specific_gravity: 2.7, void_ratio: 0.6, extra: 1 });
try {
  await init(new Uint8Array());
} catch (e) {
  if (e instanceof GeotechError) {
    const k: string = e.kind;
    const a: string = e.argument;
    const r: string = e.reason;
    void [k, a, r];
  }
}
void [plain, same, u, withSettings, q, batch, fp, m, yaml, count, info, exact];

// Both loader names accept the bundled module without a source.
void load();
void init();
