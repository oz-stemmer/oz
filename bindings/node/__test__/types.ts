// Compile-only check of the generated index.d.ts: npm run test:types

import { analyze, stem, stemMany, type Analysis, type StemOptions } from "../index.js";

const opts: StemOptions = { aggressive: true };
const one: string = stem("evler");
const oneAggressive: string = stem("kitaplardan", opts);
const many: string[] = stemMany(["evler", "evde"], { aggressive: false });
const a: Analysis = analyze("evler");
const confidence: number = a.confidence;
const firstLabel: string | undefined = a.suffixes[0]?.label;

// @ts-expect-error the word must be a string
stem(5);
// @ts-expect-error aggressive must be a boolean
stem("evler", { aggressive: "yes" });
// @ts-expect-error stemMany takes an array
stemMany("evler");

export { one, oneAggressive, many, confidence, firstLabel };
