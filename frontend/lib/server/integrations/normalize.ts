import "server-only";

import { keyedDigest } from "@/lib/server/crypto";
import { tokenDigestKey } from "@/lib/server/env";
import { normalizePhone, toStoredPhone, type StoredPhone } from "@/lib/server/sms/phone";

/**
 * Shared field rules for anything a provider hands us (docs/connections/05).
 *
 * The provider is not trusted to have clean data: names are trimmed and
 * capped, phones go through the same strict E.164 normaliser Text Requests
 * uses, and anything that does not parse becomes an issue the owner can see,
 * never a guessed number.
 */

export const MAX_NAME_LENGTH = 120;

export function cleanName(raw: string | null | undefined): string | null {
  if (typeof raw !== "string") return null;
  const cleaned = raw
    .replace(/\p{Cc}/gu, " ")
    .replace(/\s+/g, " ")
    .trim();
  if (!cleaned) return null;
  return Array.from(cleaned).slice(0, MAX_NAME_LENGTH).join("");
}

/**
 * Keyed digest of a name, so two sources' names can be compared without
 * decrypting either. Case and spacing do not make two names different.
 */
export function nameDigest(name: string): string {
  return keyedDigest(name.toLocaleLowerCase("en-US").replace(/\s+/g, " ").trim(), "customer_name", tokenDigestKey());
}

function defaultCountryCallingCode(): string | undefined {
  return process.env.SMS_DEFAULT_COUNTRY_CALLING_CODE;
}

export type PhoneResult =
  | { kind: "ok"; stored: StoredPhone }
  | { kind: "missing" }
  | { kind: "invalid" };

/** Which E.164 number a provider's or a list's phone cell stands for, or why none. */
export type PhoneE164Result =
  | { kind: "ok"; e164: string }
  | { kind: "missing" }
  | { kind: "invalid" };

/** A default calling code is used only when it is one to three digits. */
function usableCallingCode(raw: string | undefined): string | undefined {
  return raw && /^\d{1,3}$/.test(raw) ? raw : undefined;
}

/**
 * Pure part of `normalizeProviderPhone`: no secrets, no environment, so the
 * same rule runs in Rust and is replayed against this one.
 */
export function providerPhoneE164(
  raw: string | null | undefined,
  defaultCountryCallingCode?: string,
): PhoneE164Result {
  if (typeof raw !== "string" || raw.trim() === "") return { kind: "missing" };
  try {
    const cc = usableCallingCode(defaultCountryCallingCode);
    const normalized = normalizePhone(raw, cc ? { defaultCountryCallingCode: cc } : undefined);
    return { kind: "ok", e164: normalized.e164 };
  } catch {
    return { kind: "invalid" };
  }
}

function stored(result: PhoneE164Result): PhoneResult {
  if (result.kind !== "ok") return result;
  return { kind: "ok", stored: toStoredPhone({ e164: result.e164, lastFour: result.e164.slice(-4) }) };
}

export function normalizeProviderPhone(raw: string | null | undefined): PhoneResult {
  return stored(providerPhoneE164(raw, defaultCountryCallingCode()));
}

const NANP_NATIONAL_RE = /^[2-9]\d{2}[2-9]\d{6}$/;

/**
 * Pure part of `normalizeListPhone` (see there): the E.164 number a list cell
 * stands for, given the deployment's default calling code.
 */
export function listPhoneE164(
  raw: string | null | undefined,
  defaultCountryCallingCode?: string,
): PhoneE164Result {
  if (typeof raw !== "string" || raw.trim() === "") return { kind: "missing" };
  const cleaned = raw.trim().replace(/[\s()\-.]/g, "");
  if (usableCallingCode(defaultCountryCallingCode) === "1" || cleaned.startsWith("+1")) {
    let digits: string;
    if (cleaned.startsWith("+1")) digits = cleaned.slice(2);
    else if (cleaned.startsWith("+") || cleaned.startsWith("00")) return providerPhoneE164(raw, defaultCountryCallingCode);
    else digits = cleaned.length === 11 && cleaned.startsWith("1") ? cleaned.slice(1) : cleaned;
    if (!NANP_NATIONAL_RE.test(digits)) return { kind: "invalid" };
    return providerPhoneE164(`+1${digits}`, defaultCountryCallingCode);
  }
  return providerPhoneE164(raw, defaultCountryCallingCode);
}

/**
 * Phones typed into a spreadsheet by hand.
 *
 * Lists are messier than a point of sale: "(555) 123-4567", "1-555-123-4567",
 * "555.123.4567", a number cell that lost its leading +. For North American
 * numbers (default calling code 1) the shared normaliser would turn
 * "1 555 123 4567" into +1 1555..., a real-looking number that belongs to
 * nobody on the list. So here a national number must be exactly ten digits,
 * optionally after a leading 1, with a valid area code and exchange; anything
 * else is unusable rather than guessed. Other countries use the shared rule.
 */
export function normalizeListPhone(raw: string | null | undefined): PhoneResult {
  return stored(listPhoneE164(raw, defaultCountryCallingCode()));
}

/**
 * The most an issue list ever shows about a person: first name, an initial,
 * and the last digits of the number. "Ana R. · •••• 0101".
 */
export function displayHint(name: string | null, phone: string | null | undefined): string | null {
  const parts: string[] = [];
  const cleaned = cleanName(name);
  if (cleaned) {
    const [first, ...rest] = cleaned.split(" ");
    const last = rest.at(-1);
    parts.push(last ? `${first} ${Array.from(last)[0]}.` : (first ?? ""));
  }
  const digits = typeof phone === "string" ? phone.replace(/\D/g, "") : "";
  if (digits.length >= 2) parts.push(`•••• ${digits.slice(-Math.min(4, digits.length - 1))}`);
  return parts.length ? parts.join(" · ").slice(0, 80) : null;
}
