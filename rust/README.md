# Rust in Review Boost

Review Boost's pure text and number rules, rewritten in Rust and checked call for call against
the TypeScript they replace. The server runs two of them in Rust today, through a small
WebAssembly module, with the TypeScript kept as the reference and the fallback.

## What runs in Rust, and why only that

| Rule (TypeScript original) | Rust crate | Checked against recordings | In the app |
| --- | --- | --- | --- |
| `computeSegments` (`lib/server/sms/segments.ts`) | `reviewboost-segments` | 1,295 recorded calls | **Rust**, 1.6x faster |
| `previewCost`, `estimateMessageCost` (`lib/server/sms/cost.ts`) | `reviewboost-cost` | 1,899 | **Rust** for previews, 2.8x faster on 200 recipients; single estimates use the Rust segment count |
| `normalizePhone` (`lib/server/sms/phone.ts`) | `reviewboost-phone` | 1,020 | TypeScript: 1.5x slower through WebAssembly |
| `providerPhoneE164`, `listPhoneE164`, `cleanName`, `displayHint` (`lib/server/integrations/normalize.ts`) | `reviewboost-phone`, `reviewboost-names` | 2,766 | TypeScript: equal or slower per call, and a whole 2,000-row list was 1.2x slower |
| `senderName`, `consentAttestationText` (`lib/sms/text-request-templates.ts`) | `reviewboost-sender` | 1,143 | TypeScript: the composer preview runs in the browser, and the preview and the sent text must come from one implementation |
| `detectDelimiter`, `parseCsv` (`lib/csv/parse.ts`) | `reviewboost-csv` | 1,205 | TypeScript: runs in the browser, where returning thousands of cells from WebAssembly was 1.6x slower |

The Rust itself runs 5 to 25 times faster than the TypeScript on every rule. What decides is the
call: handing a string into WebAssembly and the answer back costs about a microsecond, which is
more than most of these rules take. So a rule moved to Rust only where it still won with that
cost included, measured on Node 22 with warmed-up TypeScript (`rust-anything bench`, then the
app's own wrappers). Review Boost's server time goes to the database, the SMS provider and
encryption, not to these rules, so the speed gain is real but small; the larger gain is that the
rules now have a second, independent implementation that agrees with the first on about 140,000
generated inputs.

Left in TypeScript on purpose, without a port: quiet hours and local days (they need the time
zone database through `Intl`), encryption and digests (Node's OpenSSL is already native, and
keys should not cross into another runtime), photo resizing (the browser's canvas is native),
safe redirects (security-critical URL parsing that should stay on the platform's WHATWG parser),
sheet column matching (Unicode-aware regular expressions would multiply the module's size), the
SMS dispatch worker (it waits on the network), and the mobile app (Hermes has no WebAssembly,
and these rules are decided by the server anyway).

## Layout

```
rust/
  crates/reviewboost-*     one crate per TypeScript module, no dependencies
  reviewboost-core         re-exports them all
  reviewboost-wasm         the module the server loads: segments and cost previews only
  build-wasm.mjs           builds it into frontend/lib/server/rust/generated (committed)
  ports/*-rs               Rust anything crates: recordings of the TypeScript, replayed against the crates
  ports/gen-inputs.mjs     the seeded edge-case inputs the recordings start from
```

`frontend/lib/server/rust/core.ts` loads the module (server only) and returns `undefined`
whenever Rust should not take a call, so the TypeScript runs instead:

- `REVIEWBOOST_RUST_CORE=off` switches Rust off everywhere, with no deploy of new code;
- the module failed to load (logged once as `rust_core.load_failed`, never thrown);
- an input is not plain data Rust receives unchanged: a string with a lone surrogate, or a
  value of the wrong type, whose exact JavaScript error only JavaScript reproduces.

## How it is checked

With [Rust anything](https://github.com/erkamyaman/rust-anything) (v5.3.1, MIT):

1. `record` ran each TypeScript module on the seeded inputs, generated ones and the calls made
   by the existing unit tests, and stored every answer and error message.
2. `diff` replays those recordings against the Rust; every case matches.
3. `fuzz` ran about 140,000 fresh inputs through both; no differences.
4. `gate` passes for all six ports: formatting, Clippy, no panics where the TypeScript returns
   an error, no recorded values written into the code, the public API, and the recordings.

Then `frontend/tests/unit/rust-core-parity.test.ts` compares the shipped WebAssembly with the
TypeScript reference on the recordings and on generated batches, and the existing unit tests run
through Rust as well. CI (`rust` job) runs format, Clippy and tests, proves the committed module
is what this source builds (`node rust/build-wasm.mjs --check`), and replays every recording.

## Changing a rule

Change the TypeScript and the Rust crate together, then:

```sh
cd rust/ports
REVIEWBOOST_RUST_CORE=off rust-anything record segments-rs --count 800 \
  --node-arg=--conditions=react-server --inputs inputs/segments.jsonl \
  --from-tests -- npx vitest run tests/unit/sms-segments.test.ts tests/unit/sms-cost.test.ts
rust-anything gate segments-rs
cd .. && node build-wasm.mjs
```

Record with Rust off, or the recording would capture the Rust instead of the TypeScript. The
toolchain is pinned in `rust-toolchain.toml`; `build-wasm.mjs` also needs
`cargo install wasm-bindgen-cli --version 0.2.130 --locked`, and the ports need Rust anything at
the version CI uses (`cargo install --git https://github.com/erkamyaman/rust-anything --rev
3bccc0f4bd2af69c12e742b23e511aded533cb47 --locked rust-anything`). Do not run `rust-anything setup`:
it writes agent configuration this repository does not use.
