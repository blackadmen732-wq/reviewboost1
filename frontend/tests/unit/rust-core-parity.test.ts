import { readFileSync } from "node:fs";
import path from "node:path";

import { afterEach, describe, expect, it, vi } from "vitest";

vi.mock("server-only", () => ({}));

/**
 * The Rust core against the TypeScript it replaces, through the exact
 * WebAssembly module the server ships (lib/server/rust/generated).
 *
 * Three sources of inputs: the calls Rust anything recorded from the
 * TypeScript (rust/ports/*\/cases.jsonl), a seeded generator aimed at the
 * edges (segment boundaries, extension characters, emoji, safe-integer
 * limits), and the cases where Rust must step aside. Every answer and every
 * error message has to be identical.
 */

const load = async () => ({
  core: await import("@/lib/server/rust/core"),
  segments: await import("@/lib/server/sms/segments"),
  cost: await import("@/lib/server/sms/cost"),
});

const PORTS = path.resolve(__dirname, "../../../rust/ports");

interface RecordedCase {
  fn: string;
  args: unknown[];
}

/** Recorded cases whose arguments are plain JSON (markers decoded for -0, NaN and infinities). */
function recorded(crate: string, fn: string): unknown[][] {
  const decode = (value: unknown): unknown => {
    if (Array.isArray(value)) return value.map(decode);
    if (value && typeof value === "object") {
      const entries = Object.entries(value);
      if (entries.length === 1 && entries[0]![0] === "$num") {
        return { "-0": -0, NaN: Number.NaN, Infinity: Infinity, "-Infinity": -Infinity }[entries[0]![1] as string];
      }
      if (entries.some(([key]) => key.startsWith("$"))) throw new Error("marker");
      return Object.fromEntries(entries.map(([key, v]) => [key, decode(v)]));
    }
    return value;
  };
  const out: unknown[][] = [];
  for (const line of readFileSync(path.join(PORTS, crate, "cases.jsonl"), "utf8").split("\n")) {
    if (!line) continue;
    const c = JSON.parse(line) as RecordedCase;
    if (c.fn !== fn) continue;
    try {
      out.push(decode(c.args) as unknown[]);
    } catch {
      // A value JSON cannot hold (undefined, a lone surrogate): covered below.
    }
  }
  return out;
}

/** mulberry32: the same inputs on every run. */
function rng(seed: number) {
  let a = seed;
  return () => {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const ALPHABET = ["a", "Z", "7", " ", "\n", "€", "^", "{", "|", "\f", "é", "ñ", "Δ", "’", "ï", "😀", "👍🏽", "中", " ", "\r"];

function body(random: () => number): string {
  const length = [0, 1, 69, 70, 71, 152, 153, 154, 159, 160, 161, 306, 307][Math.floor(random() * 13)]! + Math.floor(random() * 3);
  const gsmOnly = random() < 0.5;
  let s = "";
  while (s.length < length) {
    const ch = ALPHABET[Math.floor(random() * (gsmOnly ? 10 : ALPHABET.length))]!;
    s += ch;
  }
  return s;
}

/** The answer or the error message, so both are compared. */
function outcome<T>(fn: () => T): { ok: T } | { error: string } {
  try {
    return { ok: fn() };
  } catch (error) {
    return { error: (error as Error).message };
  }
}

afterEach(() => {
  vi.unstubAllEnvs();
  vi.resetModules();
});

describe("Rust core — loading", () => {
  it("loads the shipped WebAssembly module", async () => {
    const { core } = await load();
    expect(core.rustCore()).not.toBeNull();
  });

  it("REVIEWBOOST_RUST_CORE=off switches back to TypeScript, with the same answers", async () => {
    vi.stubEnv("REVIEWBOOST_RUST_CORE", "off");
    const { core, segments, cost } = await load();
    expect(core.rustCore()).toBeNull();
    expect(core.rustComputeSegments("hi")).toBeUndefined();
    expect(segments.computeSegments("a".repeat(161))).toEqual(segments.computeSegmentsTs("a".repeat(161)));
    const rate = { perSegmentMicros: 7900, currency: "USD" };
    expect(cost.previewCost(["hi", "😀"], rate)).toEqual(cost.previewCostTs(["hi", "😀"], rate));
  });
});

describe("Rust core — computeSegments", () => {
  it("matches every recorded call of the TypeScript", async () => {
    const { core, segments } = await load();
    const cases = recorded("segments-rs", "computeSegments");
    expect(cases.length).toBeGreaterThan(800);
    for (const [text] of cases) {
      expect(core.rustComputeSegments(text as string), JSON.stringify(text)).toEqual(segments.computeSegmentsTs(text as string));
    }
  });

  it("matches on 3,000 generated messages around every segment limit", async () => {
    const { core, segments } = await load();
    const random = rng(20261212);
    for (let i = 0; i < 3000; i += 1) {
      const text = body(random);
      expect(core.rustComputeSegments(text), JSON.stringify(text)).toEqual(segments.computeSegmentsTs(text));
    }
  });

  it("steps aside for a lone surrogate, which would reach Rust changed", async () => {
    const { core, segments } = await load();
    const broken = "Thanks \ud83d";
    expect(core.rustComputeSegments(broken)).toBeUndefined();
    expect(segments.computeSegments(broken)).toEqual(segments.computeSegmentsTs(broken));
  });
});

describe("Rust core — previewCost", () => {
  it("matches every recorded call of the TypeScript with a plain rate", async () => {
    const { core, cost } = await load();
    const cases = recorded("sms-cost-rs", "previewCost");
    let plain = 0;
    for (const [bodies, rate] of cases) {
      const r = core.rustPreviewCost.bind(null, bodies as string[], rate as never);
      const rust = outcome(r);
      if ("ok" in rust && rust.ok === undefined) continue; // not plain data: TypeScript keeps it
      plain += 1;
      expect(rust, JSON.stringify([bodies, rate])).toEqual(outcome(() => cost.previewCostTs(bodies as string[], rate as never)));
    }
    expect(plain).toBeGreaterThan(100);
  });

  it("matches on generated batches, rates and limits, -0 included", async () => {
    const { core, cost } = await load();
    const random = rng(7);
    const rates = [0, -0, 1, 7900, 1.5, -1, Number.NaN, Infinity, 2 ** 53 - 1, 2 ** 53, 3e15, 4.5e15];
    const currencies = ["USD", "EUR", "usd", "US", "USDX", "ÜSD", ""];
    for (let i = 0; i < 600; i += 1) {
      const bodies = Array.from({ length: Math.floor(random() * 6) }, () => body(random));
      const rate = { perSegmentMicros: rates[Math.floor(random() * rates.length)]!, currency: currencies[Math.floor(random() * currencies.length)]! };
      const rust = outcome(() => core.rustPreviewCost(bodies, rate));
      const ts = outcome(() => cost.previewCostTs(bodies, rate));
      expect(rust, JSON.stringify([bodies, rate.perSegmentMicros, rate.currency])).toEqual(ts);
      if ("ok" in ts) expect(Object.is((rust as { ok: { totalMicros: number } }).ok.totalMicros, ts.ok.totalMicros)).toBe(true);
    }
  });

  it("leaves values that are not plain data to the TypeScript, whose errors only it reproduces", async () => {
    const { core, cost } = await load();
    expect(core.rustPreviewCost(["hi"], null as never)).toBeUndefined();
    expect(core.rustPreviewCost(["hi"], { perSegmentMicros: "5", currency: "USD" } as never)).toBeUndefined();
    expect(core.rustPreviewCost([1 as never], { perSegmentMicros: 5, currency: "USD" })).toBeUndefined();
    expect(() => cost.previewCost(["hi"], null as never)).toThrow(TypeError);
  });
});
