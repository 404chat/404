import path from "path"
import fs from "fs"
import os from "os"
import { Context, Effect, Layer } from "effect"
// XDG on runtimes with a home directory; one tmp-rooted directory on workerd.
// The variants resolve through the `workerd` bundle condition, like the
// native-module stubs, so no runtime sniffing happens here.
import { roots } from "#global-roots"
import { Flock } from "./flock.js"
import { makeGlobalNode } from "./effect/app-node.js"

const app = "404" // 404: directorios propios, separados de opencode
const { data, cache, config, state, tmp } = roots(app)

// 404: primera vez tras sustituir la app Electron: trae sus chats (base de datos) a la carpeta nueva.
function migrateLegacy() {
  if (process.platform !== "win32" || process.env.XDG_DATA_HOME || process.env.OPENCODE_TEST_HOME) return
  try {
    const appdata = process.env.APPDATA
    if (!appdata) return
    const from = path.join(appdata, "chat.404.desktop", "xdg", "data", "404")
    const db = path.join(from, "opencode.db")
    const target = path.join(data, "opencode.db")
    if (!fs.existsSync(db) || fs.existsSync(target) || fs.existsSync(path.join(data, ".migrated-electron"))) return
    fs.mkdirSync(data, { recursive: true })
    fs.copyFileSync(db, target)
    if (fs.existsSync(db + "-wal")) fs.copyFileSync(db + "-wal", target + "-wal")
    fs.writeFileSync(path.join(data, ".migrated-electron"), new Date().toISOString())
  } catch {}
}
migrateLegacy()

const paths = {
  get home() {
    return process.env.OPENCODE_TEST_HOME ?? os.homedir()
  },
  data,
  bin: path.join(cache, "bin"),
  log: path.join(data, "log"),
  repos: path.join(data, "repos"),
  cache,
  config,
  state,
  tmp,
}

export const Path = paths

Flock.setGlobal({ state })

export class Service extends Context.Service<Service, Interface>()("@opencode/Global") {}

export interface Interface {
  readonly home: string
  readonly data: string
  readonly cache: string
  readonly config: string
  readonly state: string
  readonly tmp: string
  readonly bin: string
  readonly log: string
  readonly repos: string
}

export function make(input: Partial<Interface> = {}): Interface {
  // The acquired service canonicalizes default tmp; use it instead of Path.tmp for path comparisons.
  return {
    home: Path.home,
    data: Path.data,
    cache: Path.cache,
    config: Path.config,
    state: Path.state,
    tmp: input.tmp ?? Path.tmp,
    bin: Path.bin,
    log: Path.log,
    repos: Path.repos,
    ...input,
  }
}

const acquire = (input: Partial<Interface>) =>
  Effect.gen(function* () {
    const service = Service.of(make(input))
    yield* Effect.promise(() =>
      Promise.all(
        [service.data, service.config, service.state, service.log, service.bin, service.repos, service.tmp].map(
          (directory) => fs.promises.mkdir(directory, { recursive: true }),
        ),
      ),
    )
    const canonicalTmp = yield* Effect.promise(() => fs.promises.realpath(service.tmp))
    return Service.of({ ...service, tmp: input.tmp ?? canonicalTmp })
  })

const layer = Layer.effect(
  Service,
  Effect.suspend(() => acquire({ config: process.env.OPENCODE_CONFIG_DIR ?? Path.config })),
)

export const node = makeGlobalNode({ service: Service, layer: layer, deps: [] })

export const layerWith = (input: Partial<Interface>) => Layer.effect(Service, acquire(input))

export * as Global from "./global.js"
