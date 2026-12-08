# Guía de uso de 404

[English](usage.md) · [Español](usage.es.md) · [Volver al README](../README.es.md)

## 1. Crea tu cuenta

Entra en [404.chat](https://404.chat) → **Crear cuenta**. Basta un usuario y una contraseña fuerte: sin correo, sin teléfono. Después recarga saldo con criptomonedas desde la página de tu cuenta. Las peticiones que no puedes pagar se detienen antes de ejecutarse, así que no hay sorpresas en la factura.

## 2. Instala 404

Sigue la [sección de instalación](../README.es.md#instalación). Funciona en Windows y Linux.

## 3. Conecta tu cuenta

1. Abre 404 y ve a **Ajustes → Proveedores**.
2. En **404**, pulsa **Conectar**.
3. Elige cómo entrar:

   | Método | Cuándo usarlo |
   |---|---|
   | **Usuario y contraseña** | El más cómodo. Se escriben a mano, sin copiar nada. La app los cambia por una clave API ligada a este equipo. |
   | **Clave API** | Si ya creaste una clave `sk-404-…` en tu cuenta. |

Tu contraseña se usa una sola vez y no se guarda. Si vuelves a iniciar sesión en el mismo equipo, la clave anterior de ese equipo se sustituye.

## 4. Elige un modelo

Abre el selector de modelo en la caja de texto. La lista llega en vivo desde tu cuenta, con el tamaño de contexto y las capacidades (razonamiento, herramientas, visión). También puedes gestionarla en **Ajustes → Modelos**.

Consejo: para agentes de código elige un modelo con *herramientas*; añade *razonamiento* para problemas difíciles.

## 5. Trabaja en un proyecto

1. Abre la carpeta de un proyecto desde la pantalla de inicio.
2. Describe la tarea en la caja de texto. 404 lee archivos, los edita y ejecuta comandos en tu proyecto.
3. Revisa los cambios que propone y quédate con los que te gusten.

Puedes tener varias sesiones por proyecto y usar **Espacios de trabajo** para trabajar en varios worktrees de git a la vez.

## 6. Amplíalo

En **Ajustes → Extensiones** puedes añadir servidores MCP, skills y plugins. La página **Browser** permite que 404 trabaje en tu navegador con tus pestañas y sesiones; instala desde ahí la extensión de Chrome para que pueda controlarlo.

## 7. Vigila tu saldo

Cada respuesta muestra su consumo de tokens y su coste. Tu saldo actual está siempre en la [página de tu cuenta de 404.chat](https://404.chat/account).

## Solución de problemas

| Problema | Qué hacer |
|---|---|
| *Usuario o contraseña incorrectos* | Usa las credenciales de 404.chat. Tras varios fallos el acceso se bloquea unos minutos. |
| *402 / saldo insuficiente* | Recarga saldo en 404.chat. |
| *No aparece un modelo* | Revisa tu conexión; la lista se refresca cada pocos minutos. Reconecta en Ajustes → Proveedores. |
| *Windows protegió su PC* | El instalador aún no está firmado. **Más información → Ejecutar de todas formas**, tras comprobar la [suma](../README.es.md#verifica-tu-descarga). |
| *Empezar de cero* | Desconecta el proveedor en Ajustes → Proveedores, o borra la carpeta de datos (ver [Desinstalar](../README.es.md#desinstalar)). |

¿Necesitas ayuda? [@404chat](https://x.com/404chat).
