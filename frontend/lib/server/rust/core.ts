import "server-only";

import { logger } from "@/lib/server/logger";
import type { SegmentInfo, SmsEncoding } from "@/lib/server/sms/segments";
import type { MessageCostEstimate, CostPreview } from "@/lib/server/sms/cost";
import * as wasm from "./generated/reviewboost_wasm.js";
import { REVIEWBOOST_WASM_BASE64 } from "./generated/reviewboost_wasm_bytes";

/**
 * Review Boost's Rust core, loaded as WebAssembly on the server.
 *
 * The rules live in `rust/crates` and are checked, call for call, against the
 * TypeScript they replace (`rust/ports`, `tests/unit/rust-core-parity.test.ts`).
 * The TypeScript stays as the reference and the fallback: every function here
 * returns `undefined` when Rust cannot take the call, and the caller then runs
 * the TypeScript. That happens when
 *
 *   - `REVIEWBOOST_RUST_CORE=off` is set (the kill switch; no deploy needed to
 *     go back to TypeScript),
 *   - the module did not load (logged once, never thrown), or
 *   - an input is not plain data Rust can receive unchanged: a string with a
 *     lone surrogate (which would arrive as U+FFFD), or a value of the wrong
 *     type, whose exact JavaScript error only JavaScript reproduces.
 *
 * Only the calls where Rust measured faster than TypeScript, crossing
 * included, are routed here: segment counting and cost previews. The phone,
 * name, list and CSV rules are ported and verified too, but each call costs
 * more to cross into WebAssembly than it takes to run, so they stay in
 * TypeScript; rust/README.md has the numbers.
 */

type Wasm = typeof wasm;

let loaded: Wasm | null | undefined;

/** The kill switch. Anything but "off" leaves Rust on. */
export function rustCoreEnabled(): boolean {
  return process.env.REVIEWBOOST_RUST_CORE?.trim().toLowerCase() !== "off";
}

/** The loaded module, or null when it is switched off or failed to load. */
export function rustCore(): Wasm | null {
  if (!rustCoreEnabled()) return null;
  if (loaded === undefined) {
    try {
      wasm.initSync({ module: Buffer.from(REVIEWBOOST_WASM_BASE64, "base64") });
      loaded = wasm;
    } catch (error) {
      loaded = null;
      logger.warn("rust_core.load_failed", { reason: error instanceof Error ? error.name : "unknown" });
    }
  }
  return loaded;
}

/** Whether a string reaches Rust unchanged (no lone surrogates). */
export function wellFormed(value: string): boolean {
  const native = (value as unknown as { isWellFormed?: () => boolean }).isWellFormed;
  return native ? native.call(value) : !/\p{Cs}/u.test(value);
}

const ENCODINGS: readonly SmsEncoding[] = ["gsm7", "ucs2"];

/** `computeSegments`, in Rust. */
export function rustComputeSegments(text: string): SegmentInfo | undefined {
  const core = rustCore();
  if (!core || typeof text !== "string" || !wellFormed(text)) return undefined;
  const [encoding, unitCount, segments, remainingInLastSegment, perSegment] = core.segments(text);
  return {
    encoding: ENCODINGS[encoding!]!,
    unitCount: unitCount!,
    segments: segments!,
    remainingInLastSegment: remainingInLastSegment!,
    perSegment: perSegment!,
  };
}

/**
 * `previewCost`, in Rust: every body in one call. Only a plain rate (a number
 * and a string) is handed over; anything else keeps the TypeScript's own
 * errors and coercions.
 */
export function rustPreviewCost(bodies: string[], rate: { perSegmentMicros: number; currency: string }): CostPreview | undefined {
  const core = rustCore();
  if (!core || !Array.isArray(bodies) || rate === null || typeof rate !== "object") return undefined;
  const { perSegmentMicros, currency } = rate;
  if (typeof perSegmentMicros !== "number" || typeof currency !== "string" || !wellFormed(currency)) return undefined;
  for (const body of bodies) if (typeof body !== "string" || !wellFormed(body)) return undefined;

  const out = core.cost_preview(bodies, perSegmentMicros, currency);
  if (out.length === 1) throw new Error(core.cost_error_message(out[0]!));
  const perRecipient: MessageCostEstimate[] = [];
  for (let i = 3; i < out.length; i += 4) {
    perRecipient.push({
      encoding: ENCODINGS[out[i]!]!,
      unitCount: out[i + 1]!,
      segments: out[i + 2]!,
      perSegmentMicros,
      totalMicros: out[i + 3]!,
      currency,
    });
  }
  return { recipients: perRecipient.length, totalSegments: out[1]!, totalMicros: out[2]!, currency, perRecipient };
}
