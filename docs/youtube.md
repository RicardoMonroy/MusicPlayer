# Conectar tu cuenta de YouTube Music

Sin cuenta puedes buscar y reproducir casi todo YouTube Music. Conecta tu cuenta para ver **Mi biblioteca** (tus playlists y "Me gusta") y reproducir las canciones que piden sesión.

La app no te pide la contraseña: usa las cookies de una sesión que abres tú en el navegador. Se guardan solo en tu equipo.

## Antes de empezar

YouTube Music necesita [`yt-dlp`](https://github.com/yt-dlp/yt-dlp) **reciente** y un runtime de JavaScript (Deno recomendado). Sin ellos, o con un yt-dlp viejo, casi nada se reproduce, con o sin cuenta.

| Sistema | Instalar | Actualizar |
|---|---|---|
| Windows | `winget install yt-dlp.yt-dlp DenoLand.Deno` | `winget upgrade yt-dlp.yt-dlp` |
| macOS | `brew install yt-dlp deno` | `brew upgrade yt-dlp` |
| Arch / Omarchy | `sudo pacman -S yt-dlp deno` | `sudo pacman -Syu` |
| Debian / Ubuntu | `pipx install "yt-dlp[default]"` y `curl -fsSL https://deno.land/install.sh \| sh` | `pipx upgrade yt-dlp` |

Para comprobarlo:

```sh
yt-dlp -v "https://music.youtube.com/watch?v=dQw4w9WgXcQ"
```

La salida debe mostrar un runtime en la línea `JS runtimes` y no debe decir `n challenge solving failed`.

## Paso 1: abre una sesión en una ventana privada

1. Abre una **ventana privada** (o de incógnito) en Chrome, Edge o Firefox.
2. Entra a [music.youtube.com](https://music.youtube.com) e inicia sesión con tu cuenta de Google.

Usa una ventana privada para que esa sesión no se cierre ni se renueve cuando uses YouTube en tu navegador normal; si se renueva, las cookies exportadas dejan de valer.

## Paso 2: exporta las cookies

1. Instala la extensión **Get cookies.txt LOCALLY**:
   - [Chrome / Edge](https://chromewebstore.google.com/detail/get-cookiestxt-locally/cclelndahbckbenkjhflpdbgdldlbecc)
   - [Firefox](https://addons.mozilla.org/firefox/addon/get-cookies-txt-locally/)
2. Permite que la extensión funcione en ventanas privadas:
   - Chrome / Edge: **Extensiones → Get cookies.txt LOCALLY → Detalles → Permitir en modo incógnito**.
   - Firefox: **Complementos → Get cookies.txt LOCALLY → Ejecutar en ventanas privadas → Permitir**.
3. En la pestaña de music.youtube.com, abre la extensión y pulsa **Export** (formato Netscape). Se descarga un archivo `cookies.txt` (a veces llamado `music.youtube.com_cookies.txt`).
4. Cierra la ventana privada **sin cerrar sesión**.

> El archivo `cookies.txt` da acceso a tu cuenta. No lo compartas ni lo subas a ningún sitio. Bórralo de Descargas cuando termines el paso 3.

## Paso 3: conéctala en la app de escritorio

1. Abre **MusicPlayer** y ve a **YouTube Music**.
2. Pulsa **Conectar cuenta** (arriba a la derecha) y elige el `cookies.txt`.

![Botón Conectar cuenta en la vista de YouTube Music](screenshots/youtube-conectar.webp)

Al conectarse, el botón cambia a **Desconectar cuenta** y aparece la pestaña **Mi biblioteca** con tus playlists y "Me gusta".

![Búsqueda en YouTube Music con la cuenta conectada](screenshots/youtube-busqueda.webp)

La app copia las cookies a su carpeta de datos, así que ya puedes borrar el archivo descargado:

| Sistema | Carpeta de la sesión |
|---|---|
| Linux | `~/.local/share/dev.ricardo.musicplayer/ytmusic/` |
| Windows | `%APPDATA%\dev.ricardo.musicplayer\ytmusic\` |
| macOS | `~/Library/Application Support/dev.ricardo.musicplayer/ytmusic/` |

## La TUI

La app de terminal usa la misma sesión que la de escritorio en el mismo equipo: no hay que conectarla aparte. Conecta la cuenta una vez en el escritorio y reinicia la TUI.

## Desconectar o renovar

- **Desconectar**: en **YouTube Music**, pulsa **Desconectar cuenta**. Borra las cookies guardadas.
- **Renovar**: las cookies caducan con el tiempo, o cuando cierras esa sesión desde tu cuenta de Google. Si las canciones que antes sonaban empiezan a fallar con el aviso *"No se pudo reproducir…; se saltó"*, repite los pasos 1 a 3.

## Problemas comunes

| Síntoma | Causa probable | Solución |
|---|---|---|
| Casi nada se reproduce, con o sin cuenta | yt-dlp viejo o sin runtime de JavaScript | Actualiza yt-dlp e instala Deno (ver [Antes de empezar](#antes-de-empezar)). |
| Solo fallan algunas canciones | Piden sesión, o las cookies caducaron | Conecta o renueva la cuenta. |
| "Conectar cuenta" no acepta el archivo | No es un `cookies.txt` en formato Netscape | Exporta de nuevo con **Get cookies.txt LOCALLY**. |
| Mi biblioteca está vacía | Las cookies son de otra cuenta o de una sesión cerrada | Repite los pasos desde una ventana privada nueva. |
