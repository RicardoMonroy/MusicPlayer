# Conectar tu cuenta de YouTube Music

Sin cuenta puedes buscar y reproducir casi todo YouTube Music. Conecta tu cuenta para ver **Mi biblioteca** (tus playlists y "Me gusta") y reproducir las canciones que piden sesión.

Inicias sesión en una ventana de Google dentro de la app. La sesión se guarda solo en tu equipo y la app la renueva sola mientras está abierta.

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

## Conectar la cuenta

1. Abre **MusicPlayer** y ve a **YouTube Music**.
2. Pulsa **Conectar cuenta** (arriba a la derecha).
3. Inicia sesión en la ventana de Google. Se cierra sola al terminar.

![Botón Conectar cuenta en la vista de YouTube Music](screenshots/youtube-conectar.webp)

Al conectarse, el botón cambia a **Desconectar cuenta** y aparece tu contenido en **Mi biblioteca**.

![Búsqueda en YouTube Music con la cuenta conectada](screenshots/youtube-busqueda.webp)

La sesión se guarda en:

| Sistema | Carpeta de la sesión |
|---|---|
| Linux | `~/.local/share/dev.ricardo.musicplayer/ytmusic/` |
| Windows | `%APPDATA%\dev.ricardo.musicplayer\ytmusic\` |
| macOS | `~/Library/Application Support/dev.ricardo.musicplayer/ytmusic/` |

## Alternativa: archivo cookies.txt

Úsala solo si Google no te deja entrar en la ventana de la app ("Es posible que este navegador no sea seguro").

YouTube renueva las cookies de una sesión cada vez que un navegador la usa, y eso invalida las copias exportadas antes. Si exportas desde tu navegador de siempre, la app se desconecta en cuestión de horas o un día. Por eso el archivo debe salir de una sesión que no vuelvas a abrir:

1. Instala la extensión **Get cookies.txt LOCALLY** ([Chrome / Edge](https://chromewebstore.google.com/detail/get-cookiestxt-locally/cclelndahbckbenkjhflpdbgdldlbecc), [Firefox](https://addons.mozilla.org/firefox/addon/get-cookies-txt-locally/)) y permítele funcionar en ventanas privadas.
2. Abre una **ventana privada nueva** e inicia sesión en [music.youtube.com](https://music.youtube.com).
3. En **esa misma pestaña**, abre `https://www.youtube.com/robots.txt`. Debe ser la única pestaña privada abierta: esa página no renueva las cookies.
4. Exporta con la extensión (formato Netscape) y **cierra la ventana privada sin cerrar sesión**.
5. En la app: **YouTube Music → Mi biblioteca → Usar un archivo cookies.txt**.

> El archivo `cookies.txt` da acceso a tu cuenta. No lo compartas y bórralo de Descargas al terminar.

Con este método la app no puede renovar la sesión.

## La TUI

La app de terminal usa la misma sesión que la de escritorio en el mismo equipo: no hay que conectarla aparte. Conecta la cuenta una vez en el escritorio y reinicia la TUI.

## Desconectar o renovar

- **Desconectar**: en **YouTube Music**, pulsa **Desconectar cuenta**. Borra la sesión guardada.
- **Renovar**: con la ventana de Google es automático mientras la app de escritorio está abierta (también en la bandeja). Si cierras la sesión desde tu cuenta de Google o cambias la contraseña, pulsa **Conectar cuenta** otra vez.

## Problemas comunes

| Síntoma | Causa probable | Solución |
|---|---|---|
| Casi nada se reproduce, con o sin cuenta | yt-dlp viejo o sin runtime de JavaScript | Actualiza yt-dlp e instala Deno (ver [Antes de empezar](#antes-de-empezar)). |
| Solo fallan algunas canciones | Piden sesión, o la sesión caducó | Conecta la cuenta. |
| La sesión se pierde a diario | Usaste un `cookies.txt` de un navegador que sigues usando | Pulsa **Conectar cuenta** e inicia sesión en la ventana de la app. |
| La app no acepta el archivo `cookies.txt` | No es un `cookies.txt` en formato Netscape | Exporta de nuevo con **Get cookies.txt LOCALLY**. |
| Mi biblioteca está vacía | Entraste con otra cuenta | Desconecta y vuelve a conectar. |
