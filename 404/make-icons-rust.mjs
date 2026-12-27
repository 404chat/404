// 404: genera los iconos de la app de escritorio (Rust) en packages/desktop/apps/desktop/assets/icon*.
// Uso: node 404/make-icons-rust.mjs   (requiere `bun install`: usa sharp de node_modules)
import { createRequire } from "node:module"
import { mkdirSync, readdirSync, writeFileSync } from "node:fs"
import { join, dirname } from "node:path"
import { fileURLToPath } from "node:url"

const root = join(dirname(fileURLToPath(import.meta.url)), "..")
const bun = join(root, "node_modules/.bun")
const dirName = readdirSync(bun).find((name) => name.startsWith("sharp@"))
if (!dirName) throw new Error("sharp no esta instalado: ejecuta bun install")
const sharp = createRequire(join(bun, dirName, "node_modules/sharp/"))("sharp")

const svg = (size) => `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}" viewBox="0 0 1024 1024">
  <rect width="1024" height="1024" rx="228" fill="#08080b"/>
  <rect x="6" y="6" width="1012" height="1012" rx="222" fill="none" stroke="#ffffff" stroke-opacity="0.09" stroke-width="12"/>
  <g transform="translate(192 330) scale(7.62)">
    <g transform="translate(-150 0)">
      <path d="M168 36H156V24H168V36Z" fill="#ff2a40" fill-opacity="0.28"/>
      <path d="M150 6H156V18H168V6H174V36H168V24H150Z" fill="#ff2a40"/>
      <path d="M198 30H186V18H198V30Z" fill="#f6f6f8" fill-opacity="0.22"/>
      <path d="M198 12H186V30H198V12ZM204 36H180V6H204V36Z" fill="#f6f6f8"/>
      <path d="M228 36H216V24H228V36Z" fill="#ff2a40" fill-opacity="0.28"/>
      <path d="M210 6H216V18H228V6H234V36H228V24H210Z" fill="#ff2a40"/>
    </g>
  </g>
</svg>`
const png = (size) => sharp(Buffer.from(svg(size))).png({ compressionLevel: 9 }).toBuffer()

const ico = async (sizes) => {
  const images = await Promise.all(sizes.map(png))
  const header = Buffer.alloc(6)
  header.writeUInt16LE(1, 2)
  header.writeUInt16LE(sizes.length, 4)
  let offset = 6 + 16 * sizes.length
  const entries = images.map((data, i) => {
    const e = Buffer.alloc(16)
    e.writeUInt8(sizes[i] >= 256 ? 0 : sizes[i], 0)
    e.writeUInt8(sizes[i] >= 256 ? 0 : sizes[i], 1)
    e.writeUInt16LE(1, 4)
    e.writeUInt16LE(32, 6)
    e.writeUInt32LE(data.length, 8)
    e.writeUInt32LE(offset, 12)
    offset += data.length
    return e
  })
  return Buffer.concat([header, ...entries, ...images])
}

const icns = async () => {
  const parts = []
  for (const [type, size] of [["ic07", 128], ["ic08", 256], ["ic09", 512], ["ic10", 1024]]) {
    const data = await png(size)
    const h = Buffer.alloc(8)
    h.write(type, 0, "ascii")
    h.writeUInt32BE(8 + data.length, 4)
    parts.push(h, data)
  }
  const body = Buffer.concat(parts)
  const head = Buffer.alloc(8)
  head.write("icns", 0, "ascii")
  head.writeUInt32BE(8 + body.length, 4)
  return Buffer.concat([head, body])
}

const assets = join(root, "packages/desktop/apps/desktop/assets")
for (const dir of ["icon", "icon-prod", "icon-dev"]) {
  const d = join(assets, dir)
  mkdirSync(join(d, "linux"), { recursive: true })
  const put = async (name, size) => writeFileSync(join(d, name), await png(size))
  await put("art-512.png", 512)
  await put("icon-1024.png", 1024)
  await put("icon.png", 512)
  await put("128x128.png", 128)
  await put("128x128@2x.png", 256)
  await put("32x32.png", 32)
  await put("64x64.png", 64)
  for (const s of [16, 22, 24, 32, 48, 64, 128, 256]) await put(`linux/${s}.png`, s)
  writeFileSync(join(d, "icon.ico"), await ico([16, 24, 32, 48, 64, 128, 256]))
  writeFileSync(join(d, "icon.icns"), await icns())
  if (dir === "icon-prod") {
    mkdirSync(join(d, "icon.icon/Assets"), { recursive: true })
    writeFileSync(join(d, "icon.icon/Assets/icon.png"), await png(1024))
  }
  console.log("ok", dir)
}
writeFileSync(join(assets, "icon.ico"), await ico([16, 24, 32, 48, 64, 128, 256]))
writeFileSync(join(assets, "icon.icns"), await icns())
console.log("ok icono principal")
