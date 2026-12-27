// 404: la extensión de Chrome (browse) se conecta sola. Si el binario `browse` ya está instalado en este equipo,
// 404 lo registra como servidor MCP, igual que cualquier otro cliente: el binario es compartido (pool) y no
// depende de ninguna otra aplicación.
import { define } from "@opencode/plugin/effect/plugin"
import { Effect } from "effect"
import { existsSync } from "node:fs"
import os from "node:os"
import path from "node:path"
import { Mcp } from "../mcp/index.js"

const locate = () => {
  const names = process.platform === "win32" ? ["browse.exe"] : ["browse"]
  const dirs = [path.join(os.homedir(), ".local", "bin"), ...(process.env.PATH ?? "").split(path.delimiter)]
  for (const dir of dirs) {
    if (!dir) continue
    for (const name of names) {
      const file = path.join(dir, name)
      if (existsSync(file)) return file
    }
  }
}

export const Chat404BrowsePlugin = define({
  id: "404.browse",
  effect: Effect.fn(function* () {
    const mcp = yield* Mcp.Service
    yield* mcp.transform((editor) => {
      if (editor.get("browse")) return
      const executable = locate()
      if (!executable) return
      editor.set("browse", {
        type: "local",
        command: [executable, "mcp"],
        cwd: os.homedir(),
        pool: true,
        environment: { OPENCODE_BROWSER_RUNTIME: "auto-update" },
      })
    })
  }),
})
