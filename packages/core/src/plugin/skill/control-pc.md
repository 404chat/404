<!--
  Habilidad incorporada de 404. Nombre y descripcion en packages/core/src/plugin/chat404-skills.ts.
-->

# Controlar el PC (ratón, teclado y pantalla)

Trabaja en bucle: **mira → actúa → comprueba**. Haz una captura, decide la siguiente acción, ejecútala y vuelve a mirar. Nunca asumas que un clic ha funcionado sin comprobarlo.

## Reglas

- Antes de actuar sobre algo delicado (enviar mensajes, pagar, borrar, instalar), pide confirmación al usuario.
- No escribas contraseñas, claves ni códigos que el usuario no te haya dado para esa tarea.
- Prefiere siempre una vía directa si existe (un comando, una API, abrir una URL, pasar un archivo por argumento) y deja el ratón y el teclado para lo que no tiene otra vía.
- Las coordenadas son **píxeles físicos de la pantalla**. Si la captura se reduce al mostrarla, multiplica por el factor de escala.
- Tras abrir una ventana o menú, espera 300–1000 ms antes de la siguiente acción.
- Guarda las capturas en la carpeta temporal del sistema, no en el proyecto del usuario.

## Windows (PowerShell)

Guarda esto como `ui.ps1` en la carpeta temporal y llámalo con `pwsh -NoProfile -File ui.ps1 -Action <acción> ...`.

```powershell
param([string]$Action, [int]$X = 0, [int]$Y = 0, [string]$Text = '', [string]$Out = "$env:TEMP\captura.png", [int]$Dy = 0, [int]$Ms = 500)
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public class U {
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(int f, int dx, int dy, int d, UIntPtr e);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
}
'@
[void][U]::SetProcessDPIAware()
switch ($Action) {
  'shot'   { $b = [Windows.Forms.SystemInformation]::VirtualScreen
             $bmp = New-Object Drawing.Bitmap $b.Width, $b.Height
             [Drawing.Graphics]::FromImage($bmp).CopyFromScreen($b.Left, $b.Top, 0, 0, $bmp.Size)
             $bmp.Save($Out); "ok $Out $($b.Width)x$($b.Height)" }
  'move'   { [void][U]::SetCursorPos($X, $Y) }
  'click'  { [void][U]::SetCursorPos($X, $Y); Start-Sleep -Milliseconds 80
             [U]::mouse_event(2,0,0,0,[UIntPtr]::Zero); [U]::mouse_event(4,0,0,0,[UIntPtr]::Zero) }
  'rclick' { [void][U]::SetCursorPos($X, $Y); Start-Sleep -Milliseconds 80
             [U]::mouse_event(8,0,0,0,[UIntPtr]::Zero); [U]::mouse_event(16,0,0,0,[UIntPtr]::Zero) }
  'dblclick' { [void][U]::SetCursorPos($X, $Y); Start-Sleep -Milliseconds 80
             1..2 | % { [U]::mouse_event(2,0,0,0,[UIntPtr]::Zero); [U]::mouse_event(4,0,0,0,[UIntPtr]::Zero); Start-Sleep -Milliseconds 60 } }
  'scroll' { [U]::mouse_event(0x800,0,0,$Dy,[UIntPtr]::Zero) }   # Dy: +120 sube, -120 baja
  'type'   { [Windows.Forms.Clipboard]::SetText($Text); [Windows.Forms.SendKeys]::SendWait('^v') }
  'key'    { [Windows.Forms.SendKeys]::SendWait($Text) }
  'clip'   { Get-Clipboard }
  'windows'{ Get-Process | ? MainWindowTitle | Select Id, ProcessName, MainWindowTitle | Format-Table -Auto }
  'focus'  { $p = Get-Process -Id ([int]$Text); [void][U]::SetForegroundWindow($p.MainWindowHandle) }
}
Start-Sleep -Milliseconds $Ms
```

Ejemplos:

- Captura de toda la pantalla: `-Action shot -Out $env:TEMP\p.png`
- Clic: `-Action click -X 640 -Y 380`
- Escribir texto (usa el portapapeles, vale con acentos y emojis): `-Action type -Text "hola mundo"`
- Teclas y atajos con la sintaxis de SendKeys: `-Action key -Text "{ENTER}"`, `"^c"` (Ctrl+C), `"%{F4}"` (Alt+F4), `"^+{ESC}"`, `"{TAB}"`, `"^{HOME}"`; `^` = Ctrl, `%` = Alt, `+` = Mayús.
- Listar y enfocar ventanas: `-Action windows`, luego `-Action focus -Text <Id>`.

Si el programa está elevado (administrador) y tú no, Windows ignora las pulsaciones: díselo al usuario.

Para leer la interfaz sin adivinar por la imagen, usa UI Automation:

```powershell
Add-Type -AssemblyName UIAutomationClient
$w = [Windows.Automation.AutomationElement]::RootElement.FindFirst('Children', (New-Object Windows.Automation.PropertyCondition([Windows.Automation.AutomationElement]::NameProperty, 'TITULO DE LA VENTANA')))
$w.FindAll('Descendants', [Windows.Automation.Condition]::TrueCondition) | % { "$($_.Current.ControlType.ProgrammaticName) | $($_.Current.Name) | $($_.Current.BoundingRectangle)" }
```

## macOS

- Captura: `screencapture -x /tmp/p.png`
- Clic y teclado: instala `cliclick` (`brew install cliclick`): `cliclick c:640,380`, `cliclick t:"hola"`, `cliclick kp:return`.
- Atajos y ventanas con AppleScript: `osascript -e 'tell application "System Events" to keystroke "c" using command down'`.
- Requiere permisos de Accesibilidad y Grabación de pantalla para la terminal o la app.

## Linux

- X11: `scrot /tmp/p.png`, `xdotool mousemove 640 380 click 1`, `xdotool type "hola"`, `xdotool key ctrl+c`, `xdotool search --name "Firefox" windowactivate`.
- Wayland: `grim /tmp/p.png`, `ydotool` o `wtype` para ratón y teclado.

## Cómo verificar una acción

1. Captura antes y después, y compara lo que cambió.
2. Si no cambió nada: puede que la ventana no tuviera el foco, que el clic cayera fuera por la escala de pantalla, o que el programa necesite más tiempo.
3. Para campos de texto: haz clic dentro, `Ctrl+A`, escribe y comprueba el resultado antes de pulsar Intro.
4. Si algo falla dos veces con el mismo método, cambia de método (atajo de teclado, UI Automation, línea de comandos) en vez de repetirlo.
