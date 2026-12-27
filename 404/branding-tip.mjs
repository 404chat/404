// 404: texto de la pista de la pantalla de inicio (un solo proveedor). Idempotente.
import { readdirSync, readFileSync, writeFileSync } from "node:fs"
import { join, dirname } from "node:path"
import { fileURLToPath } from "node:url"
const dir = join(dirname(fileURLToPath(import.meta.url)), "..", "packages/desktop/crates/opencode-i18n/locales/official")
const es = "Inicia sesión en 404 para usar todos los modelos con una sola cuenta"
const en = "Sign in to 404 to use every model with a single account"
let n = 0
for (const f of readdirSync(dir).filter((x) => x.endsWith(".json"))) {
  const p = join(dir, f)
  const src = readFileSync(p, "utf8")
  const text = f === "es.json" || f.startsWith("es-") ? es : en
  const out = src.replace(/("home\.providerTip":\s*)"(?:[^"\\]|\\.)*"/, `$1${JSON.stringify(text)}`)
  if (out !== src) { writeFileSync(p, out); n++ }
}
console.log("providerTip:", n)
