// 404: tema rojo/negro. Idempotente: cambia la escala azul por roja y los grises oscuros por casi negros.
import { readFileSync, writeFileSync } from "node:fs"
import { join, dirname } from "node:path"
import { fileURLToPath } from "node:url"

const root = join(dirname(fileURLToPath(import.meta.url)), "..")
const files = [
  "packages/desktop/apps/desktop/assets/theme.json",
  "packages/desktop/apps/desktop/assets/themes.json",
  "packages/desktop/crates/opencode-plugin-runtime/src/theme/tokens.rs",
  "packages/ui/src/styles/tokens/colors.css",
  "packages/ui/src/styles/tokens/theme.css",
  "packages/ui/src/theme/themes/oc-2.json",
  "packages/ui/src/theme/v2/avatar.ts",
  "packages/ui/src/theme/v2/default-primitives.ts",
]
const map = {
  f5f8ff: "fff5f6", ecf1fe: "ffeceee".slice(0, 6) === "ffecee" ? "ffecee" : "ffecee", c3d4fd: "ffc3c9", a2bcff: "ff8a94",
  "7698fd": "ff5566", "3b5cf6": "ff2a40", "0b34f4": "e0182e", "3250df": "cf1b2e", "2c47c8": "b3121f",
  "263fa9": "930f1a", "22388f": "7a1420", "021945": "3a0710",
  "5c5c5c": "2a2a31", "3a3a3a": "1d1d22", "2e2e2e": "141418", "242424": "0d0d10", "161616": "08080a", "080808": "030304",
}
const re = new RegExp("#(" + Object.keys(map).join("|") + ")(?![0-9a-fA-F]{3})", "gi")
let total = 0
for (const f of files) {
  const p = join(root, f)
  let src
  try { src = readFileSync(p, "utf8") } catch { continue }
  let n = 0
  const out = src.replace(re, (_, h) => { n++; return "#" + map[h.toLowerCase()] })
  if (n) writeFileSync(p, out)
  console.log(f, n)
  total += n
}
console.log("total", total)
