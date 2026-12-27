# Firma de las actualizaciones (desde 2026-12-27)

Antes, el actualizador del cliente de escritorio no comprobaba ninguna firma:
`signature_mode: SignatureMode::Disabled`, sin claves públicas, sin secuencia
monótona. La única integridad era el SHA256 que trae el propio manifiesto por
HTTPS — quien pudiera interponerse en esa conexión con un certificado válido
para alguna CA de confianza del sistema (o escribir en los releases de GitHub)
podía colar un instalador propio y el cliente lo instalaba solo, cada 10
minutos, sin pedir nada.

## Qué cambió

- `packages/desktop/features/updater/src/config.rs`: clave pública Ed25519
  embebida, `signature_mode: SignatureMode::WhenPresent` (fase 1) y
  `enforce_monotonic_sequence: true`.
- Se exige que el manifiesto declare `app`/`artifact`/`channel` exactamente
  los esperados (`with_expected_identity`), cosa que antes no se comprobaba.
- `404/make-update-manifest.mjs` ya no escribe el manifiesto a mano: firma con
  `rune-update-sign` (la propia herramienta que trae `rune-update`, instalada
  con `cargo install --git https://github.com/anomalyco/rune --rev
  591bc516d500b169855c176a50eab40f38c11dec --features manifest-sign --bin
  rune-update-sign rune-update`, ya en `~/.cargo/bin` de esta máquina).
- La semilla de firma vive en `secretos/update-signing-seed.b64` (fuera del
  repositorio, ver `secretos/README.md`). **Hay que copiarla a un sitio
  seguro fuera de este PC**; si se pierde, no se pueden firmar más releases
  con la misma clave.

## Por qué `WhenPresent` y no `Required` todavía

Los clientes instalados antes de esta versión no tienen la clave pública
compilada. Si se exigiera la firma ya, el primer parche que la active
seguiría viajando sin firma él mismo (nadie puede verificarlo porque aún no
tiene la clave) — es el único paso que queda ciego, inevitable en cualquier
cierre de esta cadena. A partir de ese parche, todos los que lo reciban ya
comprueban la firma cuando está presente.

**Pendiente**: cuando la mayoría de clientes haya actualizado a una versión
con la clave embebida (dar unas semanas), cambiar en `config.rs`:

```rust
signature_mode: SignatureMode::Required,
```

y publicar esa versión. A partir de ahí ningún binario sin firma válida se
instala.

## Cómo firmar un release

```sh
export UPDATE_SIGNING_SEED_FILE=/ruta/a/secretos/update-signing-seed.b64  # opcional, ya es la ruta por defecto
node 404/make-update-manifest.mjs <carpeta-con-los-paquetes> <version> [canal] [notas]
```

Necesita `rune-update-sign` en el PATH (o `RUNE_UPDATE_SIGN_BIN` apuntando al
binario).
