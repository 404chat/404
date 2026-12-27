// 404: único proveedor de la app. Endpoint fijo (ia.404.chat/v1), acceso por clave API o por usuario y contraseña.
import { define } from "@opencode/plugin/effect/plugin"
import { Form } from "@opencode/schema/form"
import { Credential } from "../../credential.js"
import { Duration, Effect, Schedule, Schema } from "effect"
import { HttpClient, HttpClientRequest, HttpClientResponse } from "effect/http"
import os from "node:os"
import { Integration } from "../../integration.js"
import { Money } from "@opencode/schema/money"
import { Model } from "../../model.js"
import type { PluginInternal } from "../internal.js"

export const CHAT404_ID = "404"
export const CHAT404_ORIGIN = "https://code.404.chat"
export const CHAT404_BASE_URL = `${CHAT404_ORIGIN}/v1`

const integrationID = Integration.ID.make(CHAT404_ID)
const loginMethodID = Integration.MethodID.make("login")
const requestTimeout = "15 seconds"
const maxExpiry = 8_640_000_000_000_000

const RemoteModel = Schema.Struct({
  id: Schema.NonEmptyString,
  name: Schema.optional(Schema.String),
  capabilities: Schema.optional(Schema.Array(Schema.String)),
  context_length: Schema.optional(Schema.NullOr(Schema.Number)),
  max_output_tokens: Schema.optional(Schema.NullOr(Schema.Number)),
  default: Schema.optional(Schema.Boolean),
  // Precios de 404.chat en euros por millón de tokens; la app los trata como la moneda de la cuenta.
  pricing: Schema.optional(Schema.Struct({ input: Schema.optional(Schema.String), output: Schema.optional(Schema.String), cached_input: Schema.optional(Schema.String) })),
})
const ModelsResponse = Schema.Struct({ data: Schema.Array(RemoteModel) })
const LoginResponse = Schema.Struct({ key: Schema.NonEmptyString, username: Schema.optional(Schema.String) })
type Remote = typeof RemoteModel.Type

export const Chat404Plugin = define({
  id: "404.provider",
  effect: Effect.fn(function* (ctx) {
    const http = yield* HttpClient.HttpClient
    const state = { models: [] as readonly Remote[], hash: "[]" }

    yield* ctx.integration.transform((integrations) => {
      integrations.update(integrationID, (integration) => (integration.name = "404"))
      integrations.method.update({
        integrationID,
        method: { id: loginMethodID, type: "oauth", label: "Iniciar sesión con usuario y contraseña", form: loginForm },
        authorize: (answer) =>
          Effect.gen(function* () {
            const username = String(answer.username ?? "").trim()
            const password = String(answer.password ?? "")
            const totp = String(answer.totp ?? "").trim()
            if (!username || !password) return yield* Effect.fail(new Error("Escribe usuario y contraseña"))
            const response = yield* http
              .execute(
                HttpClientRequest.post(`${CHAT404_BASE_URL}/auth/device`).pipe(
                  HttpClientRequest.acceptJson,
                  HttpClientRequest.bodyJsonUnsafe({ username, password, device: os.hostname(), ...(totp ? { totp } : {}) }),
                ),
              )
              .pipe(
                Effect.timeout(requestTimeout),
                Effect.mapError(() => new Error("No se pudo contactar con 404.chat")),
              )
            if (response.status === 401) {
              const body = yield* response.text.pipe(Effect.orElseSucceed(() => ""))
              if (body.includes("totp_required"))
                return yield* Effect.fail(new Error("Tu cuenta tiene verificación en dos pasos: escribe el código de dos pasos"))
              if (body.includes("invalid_totp")) return yield* Effect.fail(new Error("Código de dos pasos incorrecto"))
              return yield* Effect.fail(new Error("Usuario o contraseña incorrectos"))
            }
            if (response.status === 429) return yield* Effect.fail(new Error("Demasiados intentos, espera unos minutos"))
            if (response.status < 200 || response.status >= 300)
              return yield* Effect.fail(new Error(`404.chat rechazó el inicio de sesión (${response.status})`))
            const login = yield* HttpClientResponse.schemaBodyJson(LoginResponse)(response).pipe(
              Effect.mapError(() => new Error("Respuesta de 404.chat no válida")),
            )
            const credential = Credential.OAuth.make({
              type: "oauth",
              methodID: loginMethodID,
              access: login.key,
              refresh: "",
              expires: maxExpiry,
              metadata: { username: login.username ?? username },
            })
            // Sin URL: el cliente no abre el navegador.
            return { mode: "auto" as const, url: "", instructions: "", callback: Effect.succeed(credential) }
          }),
        refresh: (value) => Effect.succeed(value),
        label: (value) => (typeof value.metadata?.username === "string" ? value.metadata.username : undefined),
      })
      integrations.method.update({ integrationID, method: { type: "key", label: "Clave API de 404 (sk-404-…)" } })
      integrations.method.update({ integrationID, method: { type: "env", names: ["CHAT404_API_KEY", "N404_API_KEY"] } })
    })

    yield* ctx.provider.transform((providers) => {
      providers.update(CHAT404_ID, (provider) => {
        provider.name = "404"
        provider.integrationID = integrationID
        provider.package = "@opencode/ai/providers/openai-compatible"
        provider.settings = { baseURL: CHAT404_BASE_URL, provider: CHAT404_ID }
      })
      for (const item of state.models.length > 0 ? state.models : fallback) {
        providers.models.update(CHAT404_ID, item.id, (model) => {
          const caps = item.capabilities ?? []
          model.modelID = Model.ID.make(item.id)
          model.name = item.name || item.id
          model.capabilities = {
            tools: caps.includes("tools"),
            input: ["text", ...(caps.includes("vision") ? ["image"] : [])],
            output: ["text"],
          }
          const price = (value: string | undefined) => Money.USDPerMillionTokens.make(Number.isFinite(Number(value)) ? Number(value) : 0)
          model.cost = item.pricing
            ? [{ input: price(item.pricing.input), output: price(item.pricing.output), cache: { read: price(item.pricing.cached_input), write: price(item.pricing.input) } }]
            : []
          if (typeof item.context_length === "number" && item.context_length > 0) model.limit.context = item.context_length
          if (typeof item.max_output_tokens === "number" && item.max_output_tokens > 0)
            model.limit.output = item.max_output_tokens
        })
      }
    })

    // El catálogo es público: se refresca solo para que los modelos nuevos de 404.chat aparezcan sin actualizar la app.
    const refresh = http
      .execute(HttpClientRequest.get(`${CHAT404_BASE_URL}/models`).pipe(HttpClientRequest.acceptJson))
      .pipe(
        Effect.flatMap(HttpClientResponse.schemaBodyJson(ModelsResponse)),
        Effect.timeout(requestTimeout),
        Effect.flatMap((response) => {
          const models = response.data.filter((item) => item.id.length > 0)
          const hash = JSON.stringify(models)
          if (models.length === 0 || hash === state.hash) return Effect.void
          state.models = models
          state.hash = hash
          return ctx.provider.reload()
        }),
        Effect.catch(() => Effect.void),
      )
    yield* refresh.pipe(
      Effect.repeat(Schedule.spaced(Duration.minutes(10))),
      Effect.forkScoped({ startImmediately: true }),
    )
  }),
} satisfies PluginInternal.InternalPlugin)

const loginForm = Form.Fields.make([
  { type: "string", key: "username", title: "Usuario de 404.chat", required: true },
  { type: "string", key: "password", title: "Contraseña", required: true, secret: true },
  { type: "string", key: "totp", title: "Código de dos pasos (solo si lo tienes activado)", required: false },
])
const fallback: readonly Remote[] = [
  { id: "deepseek-404", name: "DeepSeek 404", capabilities: ["reasoning", "tools", "vision"], context_length: 1_000_000, max_output_tokens: 131_072 },
]
