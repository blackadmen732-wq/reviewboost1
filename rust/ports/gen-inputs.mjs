// Deterministic edge-case inputs for `rust-anything record --inputs`.
// Run: node rust/ports/gen-inputs.mjs  (writes rust/ports/inputs/*.jsonl)
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const out = join(dirname(fileURLToPath(import.meta.url)), "inputs");
mkdirSync(out, { recursive: true });

let seed = 0x5eed1234;
const rand = () => ((seed = (seed * 1103515245 + 12345) >>> 0) / 2 ** 32);
const pick = (a) => a[Math.floor(rand() * a.length)];
const int = (lo, hi) => lo + Math.floor(rand() * (hi - lo + 1));

const GSM = "@£$¥èéùìòÇ\nØø\rÅåΔ_ΦΓΛΩΠΨΣΘΞÆæßÉ !\"#¤%&'()*+,-./0123456789:;<=>?¡ABCDEFGHIJKLMNOPQRSTUVWXYZÄÖÑÜ§¿abcdefghijklmnopqrstuvwxyzäöñüà";
const EXT = "\f^{}\\[~]|€";
const UNI = ["’", "“", "é", "😀", "👍🏽", "中", "ç", "Ā", " ", "​", "﻿", "🇺🇸", "ñ", "€"];
const str = (n, alphabet) => Array.from({ length: n }, () => pick(alphabet)).join("");
const lines = {};
// JSON has no `undefined`: rust-anything reads the `$undefined` marker as one.
const mark = (v) => (v === undefined ? { $undefined: true } : v);
const add = (file, fn, args) => (lines[file] ??= []).push(JSON.stringify({ fn, args: args.map(mark) }));

// --- SMS segments and cost -------------------------------------------------
const bodies = [""];
for (const n of [1, 69, 70, 71, 134, 135, 152, 153, 154, 159, 160, 161, 200, 305, 306, 307, 459, 460, 461, 1000]) {
  bodies.push(str(n, [...GSM]));
  bodies.push(str(n - 1, [...GSM]) + pick([...EXT]));
  bodies.push(str(Math.max(0, n - 1), [...GSM]) + pick(UNI));
  bodies.push(str(n, [...GSM, ...EXT]));
  bodies.push(str(Math.floor(n / 2), [...GSM, ...UNI]));
  bodies.push("a".repeat(Math.max(0, n - 2)) + "😀");
  bodies.push("😀".repeat(Math.ceil(n / 2)));
  bodies.push("{".repeat(Math.ceil(n / 2)));
}
for (let i = 0; i < 300; i++) bodies.push(str(int(0, 480), rand() < 0.5 ? [...GSM, ...EXT] : [...GSM, ...EXT, ...UNI]));
for (const b of bodies) add("segments", "computeSegments", [b]);

const rates = [
  { perSegmentMicros: 7900, currency: "USD" },
  { perSegmentMicros: 0, currency: "EUR" },
  { perSegmentMicros: 1, currency: "GBP" },
  { perSegmentMicros: Number.MAX_SAFE_INTEGER, currency: "USD" },
  { perSegmentMicros: Math.floor(Number.MAX_SAFE_INTEGER / 3), currency: "USD" },
  { perSegmentMicros: -1, currency: "USD" },
  { perSegmentMicros: 1.5, currency: "USD" },
  { perSegmentMicros: Number.MAX_SAFE_INTEGER + 1, currency: "USD" },
  { perSegmentMicros: 7900, currency: "usd" },
  { perSegmentMicros: 7900, currency: "US" },
  { perSegmentMicros: 7900, currency: "USDX" },
  { perSegmentMicros: 7900, currency: "ÜSD" },
];
for (const b of bodies.slice(0, 160)) add("sms-cost", "estimateMessageCost", [b, pick(rates)]);
for (const r of rates) add("sms-cost", "estimateMessageCost", ["Thanks for visiting today. How did we do? https://reviewboost.fit/q/abc", r]);
for (let i = 0; i < 80; i++) {
  const n = int(0, 12);
  add("sms-cost", "previewCost", [Array.from({ length: n }, () => pick(bodies)), pick(rates)]);
}
add("sms-cost", "previewCost", [[], rates[0]]);
add("sms-cost", "previewCost", [Array(3).fill("x".repeat(400)), { perSegmentMicros: Math.floor(Number.MAX_SAFE_INTEGER / 4), currency: "USD" }]);

// --- Phones --------------------------------------------------------------
const phones = [
  "+15551234567", "+442071838750", "0044 20 7183 8750", "(555) 123-4567", "555.123.4567", "1-555-123-4567",
  "15551234567", "5551234567", "+1 (212) 555-0101", "+1 212 155 0101", "+1 112 555 0101", "+12125550101",
  "", "   ", "+", "+0123456789", "+1234567", "+12345678", "+123456789012345", "+1234567890123456",
  "00", "0012125550101", "+1-212-555-0101 ext 2", "212-555-0101x", "２１２５５５０１０１", "+1\t212\n555 0101",
  "07911 123456", "07911123456", "0", "abc", "+44 (0) 20 7183 8750", "+1 800 FLOWERS", "+33 6 12 34 56 78",
  "+91-98765-43210", "＋15551234567", "+1 212 555 010", "1 212 555 0101", "1-212-555-0101", "2125550101",
  "212 555 0101", "(212)5550101", "212.555.0101", "+1 (212) 555 0101", "  +1 212 555 0101  ", "+1_212_555_0101",
];
for (let i = 0; i < 150; i++) {
  const digits = str(int(1, 17), [..."0123456789"]);
  phones.push(pick(["", "+", "00", "0", "1", "+1", "+44", "(", " "]) + digits.replace(/(\d{3})(?=\d)/g, (m) => m + pick(["", " ", "-", ".", ")", "("])));
}
const ccs = [undefined, "1", "44", "+1", "+44", "353", "1234", "", "x", "0", " 1"];
for (const p of phones) {
  add("phone", "normalizePhone", [p]);
  add("phone", "normalizePhone", [p, { defaultCountryCallingCode: pick(ccs.filter((c) => c !== undefined)) }]);
  add("phone", "normalizePhone", [p, {}]);
  add("list-normalize", "providerPhoneE164", [p, pick(ccs)]);
  add("list-normalize", "listPhoneE164", [p, pick(ccs)]);
  add("list-normalize", "listPhoneE164", [p, "1"]);
  add("list-normalize", "listPhoneE164", [p, undefined]);
}
for (const v of [null, undefined]) {
  add("list-normalize", "providerPhoneE164", [v, "1"]);
  add("list-normalize", "listPhoneE164", [v, "1"]);
}

// --- Names, hints, sender names ---------------------------------------------
const names = [
  "Ana Rodríguez", "  ana   rodríguez ", "Zoë", "Jean-Luc Picard", "O'Brien", "李 小龍", "😀 Smiley Face",
  "Ana\u0000Rod", "Ana\tR\nX", "\u0085next line", " nbsp ", " sep", "﻿BOM name", "x".repeat(300),
  "é".repeat(130), "👍🏽".repeat(70), "", "   ", "\u0007bell", "First Middle Last", "A B", "Ä", "Mc Donald's Diner & Grill",
];
for (let i = 0; i < 120; i++) names.push(str(int(0, 140), [..."abcdefgh  ", ...UNI, "\t", "\n", "\u0000", "\u007f", "\u009f", " ", "　"]));
for (const n of names) {
  add("list-normalize", "cleanName", [n]);
  add("list-normalize", "displayHint", [n, pick(phones)]);
  add("text-templates", "senderName", [n]);
  add("text-templates", "consentAttestationText", [n]);
}
for (const v of [null, undefined]) {
  add("list-normalize", "cleanName", [v]);
  add("list-normalize", "displayHint", [v, null]);
  add("list-normalize", "displayHint", [v, "+15551234567"]);
  add("list-normalize", "displayHint", ["Ana R", v]);
}
for (const p of ["1", "12", "123", "", "+", "abc", "+1 555"]) add("list-normalize", "displayHint", [null, p]);

// --- CSV ------------------------------------------------------------------
const cells = ["Ana", "Ana R", "+1 555 123 4567", '"quoted, comma"', '"a ""quote"" here"', '"multi\nline"', "=SUM(A1)", "", " padded ", "Zoë", "😀", "x;y", "tab\there", '"un"terminated', "'apostrophe", " nb "];
const csvs = [
  "", "﻿", "﻿Name,Phone\nAna,+15551234567\n", "Name;Phone\r\nAna;+15551234567\r\n", "Name\tPhone\nAna\t555\n",
  "Client list 2026\n\nName,Phone\nAna,1\n", 'a,"b\nc",d\n', 'a,"b""c",d', '"unterminated', 'x,"y"z,w', "a,b,c\r", "\r\n\r\n", "a\rb\rc",
  ",,,\n,,,", "a,b\n\nc,d\n", '  "lead space quote" ,b', "h1,h2\n" + Array.from({ length: 30 }, (_, i) => `n${i},${i}`).join("\n"),
  Array.from({ length: 40 }, (_, i) => `c${i}`).join(","), "only;semi;colons\nand,commas", "\t\t\t\na,b,c",
];
for (let i = 0; i < 150; i++) {
  const delim = pick([",", ";", "\t"]);
  const eol = pick(["\n", "\r\n", "\r"]);
  const rows = int(0, 30);
  csvs.push((rand() < 0.2 ? "﻿" : "") + Array.from({ length: rows }, () => Array.from({ length: int(1, 8) }, () => pick(cells)).join(delim)).join(eol) + (rand() < 0.5 ? eol : ""));
}
csvs.push(Array.from({ length: 2100 }, (_, i) => `name ${i},+1555${String(i).padStart(7, "0")}`).join("\n"));
for (const c of csvs) {
  add("csv-parse", "parseCsv", [c]);
  add("csv-parse", "detectDelimiter", [c]);
}

for (const [file, ls] of Object.entries(lines)) writeFileSync(join(out, `${file}.jsonl`), ls.join("\n") + "\n");
console.log(Object.fromEntries(Object.entries(lines).map(([k, v]) => [k, v.length])));
