// 404: marca en los catalogos de la app de escritorio (Rust). Idempotente.
import { readdirSync, readFileSync, writeFileSync, statSync } from "node:fs"
import { join, dirname } from "node:path"
import { fileURLToPath } from "node:url"

const root = join(dirname(fileURLToPath(import.meta.url)), "..")
const base = join(root, "packages/desktop/crates/opencode-i18n/locales")
let files = 0, changed = 0
const walk = (d) => {
  for (const n of readdirSync(d)) {
    const p = join(d, n)
    if (statSync(p).isDirectory()) walk(p)
    else if (n.endsWith(".json")) {
      files++
      const src = readFileSync(p, "utf8")
      const out = src
        .replace(/OpenCode \(Rune\)/g, "404")
        .replace(/\bOpenCode\b/g, "404")
        .replace(/(opencode\.ai)(?=[\/"\s])/g, "404.chat")
      if (out !== src) { writeFileSync(p, out); changed++ }
    }
  }
}
walk(base)
console.log(`404 branding i18n: ${changed}/${files}`)
