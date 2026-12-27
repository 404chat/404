// Genera el manifiesto de actualizaciones (schema 1) de 404.chat a partir de los paquetes de package.ps1.
// Uso: node 404/make-update-manifest.mjs <carpeta con los paquetes> <version> [canal=stable] [notas]
// Deja <canal>.json junto a los paquetes; se sube todo a UPDATES_DIR del servidor (404.chat/update/).
import { createHash } from "node:crypto"
import { readFileSync, readdirSync, statSync, writeFileSync } from "node:fs"
import { join } from "node:path"

const [dir, version, channel = "stable", notes = ""] = process.argv.slice(2)
if (!dir || !version) throw new Error("uso: make-update-manifest.mjs <carpeta> <version> [canal] [notas]")

const BASE = process.env.UPDATE_BASE_URL ?? "https://404.chat/update"
const sha256 = (file) => createHash("sha256").update(readFileSync(file)).digest("hex")
const targets = {}
for (const name of readdirSync(dir)) {
  const m = name.match(/^OpenCode-Rune-.+-windows-(x64|arm64)(-setup\.exe|\.tar\.zst|\.zip)$/)
  if (!m) continue
  const file = join(dir, name)
  const key = { ".tar.zst": `windows-${m[1]}-zst`, ".zip": `windows-${m[1]}`, "-setup.exe": `windows-${m[1]}-setup` }[m[2]]
  targets[key] = { url: `${BASE}/${name}`, size: statSync(file).size, sha256: sha256(file) }
}
if (!targets["windows-x64-zst"] && !targets["windows-arm64-zst"]) throw new Error("no hay .tar.zst en " + dir)

const manifest = {
  schema: 1,
  app: "opencode",
  artifact: "desktop-rune",
  channel,
  sequence: Math.floor(Date.now() / 1000),
  release: { version, notes, rollout_percent: 100, targets },
}
writeFileSync(join(dir, `${channel}.json`), JSON.stringify(manifest, null, 2))
console.log(`${channel}.json: ${Object.keys(targets).join(", ")}`)
