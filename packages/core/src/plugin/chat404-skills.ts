// 404: habilidades incorporadas (para todos los usuarios) y filtro de habilidades de proyectos personales.
import { define } from "@opencode/plugin/effect/plugin"
import { Effect } from "effect"
import { AbsolutePath } from "../schema.js"
import { Skill } from "../skill.js"
import controlPc from "./skill/control-pc.md" with { type: "text" }

const builtin = [
  {
    id: "control-pc",
    name: "control-pc",
    description:
      "Controla el ordenador del usuario como lo haria una persona: ver la pantalla (capturas), mover el raton, hacer clic, escribir con el teclado, usar atajos, desplazarse, cambiar de ventana y usar el portapapeles. Usala cuando haya que manejar una aplicacion con interfaz grafica, rellenar formularios, pulsar botones o automatizar tareas que no se pueden hacer solo con comandos.",
    content: controlPc,
  },
] as const

// Habilidades de proyectos concretos del usuario (servidores, despliegues propios): no se ofrecen en 404.
const hidden = [/^clifor/i, /^anubis/i, /proxmox/i]

export const Chat404SkillsPlugin = define({
  id: "404.skills",
  effect: Effect.fn(function* () {
    const skills = yield* Skill.Service
    yield* skills.transform((editor) => {
      for (const item of editor.list()) {
        if (hidden.some((re) => re.test(item.name) || re.test(String(item.id)))) editor.remove(String(item.id))
      }
      for (const item of builtin) {
        editor.add(
          Skill.Info.make({
            id: Skill.ID.make(item.id),
            name: Skill.Name.make(item.name),
            description: item.description,
            path: AbsolutePath.make(`skill://${item.id}/SKILL.md`),
            content: item.content,
          }),
        )
      }
    })
  }),
})