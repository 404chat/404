<p align="center">
  <img src="assets/banner.svg" alt="404 — agente de programación para 404.chat" width="100%">
</p>

<p align="center">
  <a href="../../releases/latest"><img alt="Última versión" src="https://img.shields.io/github/v/release/404chat/404?style=for-the-badge&color=ff2a40&labelColor=0f0f13&label=versi%C3%B3n"></a>
  <img alt="Plataformas" src="https://img.shields.io/badge/plataforma-Windows%20%7C%20Linux-ff2a40?style=for-the-badge&labelColor=0f0f13">
  <img alt="Modelos" src="https://img.shields.io/badge/modelos-sin%20censura-ff2a40?style=for-the-badge&labelColor=0f0f13">
  <a href="https://404.chat"><img alt="404.chat" src="https://img.shields.io/badge/404.chat-abrir-ff2a40?style=for-the-badge&labelColor=0f0f13"></a>
</p>

<p align="center">
  <a href="README.md">English</a> · <b>Español</b> ·
  <a href="docs/usage.es.md">Guía de uso</a> ·
  <a href="https://docs.404.chat">Documentación de la API</a> ·
  <a href="SECURITY.md">Seguridad</a>
</p>

---

## Qué es 404

**404** es un agente de escritorio y terminal que lee, escribe, edita y ejecuta código en tu máquina. Está hecho para funcionar directamente con tu cuenta de [404.chat](https://404.chat): un solo proveedor, un endpoint fijo y la lista en vivo de todos los modelos que puedes usar.

404.chat sirve **modelos sin censura**. La app no añade ninguna capa de moderación entre tú y el modelo, y nunca reescribe ni bloquea un prompt.

| | |
|---|---|
| **Inicia sesión, no pegues** | Entra con tu usuario y contraseña de 404.chat. Sin copiar claves, útil en máquinas virtuales sin portapapeles. Una clave `sk-404-…` también funciona. |
| **Tu saldo, tus modelos** | La app usa el saldo de tu cuenta y lista en vivo los modelos de tu plan. Los modelos nuevos aparecen sin actualizar. |
| **Pago por token** | Saldo prepago en euros, cobro exacto por petición. Sin suscripción. |
| **Agente completo** | Proyectos, sesiones, herramientas, servidores MCP, skills, plugins, terminal, worktrees, panel de navegador y extensión de Chrome para controlar el navegador. |
| **Independiente** | Carpeta de instalación, datos, puerto de servicio y esquema de enlaces propios. Convive con cualquier otra herramienta sin compartir ajustes. |

## Instalación

### Windows 10/11 (x64)

```powershell
irm https://raw.githubusercontent.com/404chat/404/main/install.ps1 | iex
```

O descarga `404-win-x64.exe` desde [Releases](../../releases/latest) y ejecútalo.

> [!NOTE]
> El instalador todavía no está firmado, así que SmartScreen puede mostrar *«Windows protegió su PC»*. Pulsa **Más información → Ejecutar de todas formas**. Si quieres estar seguro, verifica la descarga con la suma de comprobación de abajo.

### Linux (x86_64)

```bash
curl -fsSL https://raw.githubusercontent.com/404chat/404/main/install.sh | bash
```

O elige el paquete de tu distribución en [Releases](../../releases/latest):

| Formato | Archivo | Instalar |
|---|---|---|
| AppImage | `404-linux-x86_64.AppImage` | `chmod +x 404-linux-x86_64.AppImage && ./404-linux-x86_64.AppImage` |
| Debian / Ubuntu | `404-linux-amd64.deb` | `sudo apt install ./404-linux-amd64.deb` |
| Fedora / openSUSE | `404-linux-x86_64.rpm` | `sudo dnf install ./404-linux-x86_64.rpm` |

### Verifica tu descarga

Cada versión incluye un archivo `SHA256SUMS`. Los scripts de instalación lo comprueban solos. A mano:

```powershell
# Windows
(Get-FileHash 404-win-x64.exe -Algorithm SHA256).Hash.ToLower()
```

```bash
# Linux
sha256sum -c --ignore-missing SHA256SUMS
```

El valor debe coincidir con la línea de tu archivo en `SHA256SUMS`.

### Instalar una versión concreta

```powershell
$env:N404_VERSION = '0.1.1'; irm https://raw.githubusercontent.com/404chat/404/main/install.ps1 | iex
```

```bash
N404_VERSION=0.1.1 curl -fsSL https://raw.githubusercontent.com/404chat/404/main/install.sh | bash
```

## Primer uso

1. Abre **404**.
2. Ve a **Ajustes → Proveedores → 404 → Conectar**.
3. Escribe tu **usuario y contraseña** de 404.chat (o pega una clave API).
4. Elige un modelo en el selector y empieza a trabajar.

¿Sin cuenta? Créala en **[404.chat](https://404.chat)** (basta un usuario y una contraseña) y recarga saldo allí. El recorrido completo está en la [guía de uso](docs/usage.es.md).

## Desinstalar

- **Windows**: Configuración → Aplicaciones → *404* → Desinstalar.
- **Linux**: `sudo apt remove 404` / `sudo dnf remove 404`, o borra `~/.local/bin/404`.

Tus sesiones están en una carpeta de datos aparte (`%APPDATA%\chat.404.desktop` en Windows, `~/.config/chat.404.desktop` en Linux); bórrala también para una eliminación completa.

## Seguridad

- La app solo habla con `https://code.404.chat` por TLS.
- Tu contraseña se envía una vez, al iniciar sesión, para cambiarla por una clave API ligada a tu equipo. La contraseña **no se guarda**; solo la clave, en la carpeta de datos de la app.
- 404.chat no registra prompts ni respuestas.
- Puedes revocar la clave del equipo cuando quieras desde tu cuenta en 404.chat.

¿Has encontrado una vulnerabilidad? Lee [SECURITY.md](SECURITY.md).

## Términos

El uso de 404 y del servicio 404.chat se rige por los [Términos de servicio](https://404.chat/terms), la [Política de privacidad](https://404.chat/privacy) y la [Política de cookies](https://404.chat/cookies). Eres responsable de lo que generes y ejecutes.

El software de terceros incluido en 404 figura en [NOTICE](NOTICE).

---

<p align="center"><sub>© 2026 404.chat · <a href="https://404.chat">404.chat</a> · <a href="https://x.com/404chat">@404chat</a></sub></p>
