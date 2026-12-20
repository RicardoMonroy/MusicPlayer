# Guía de la TUI (app de terminal)

`musicplayer-tui` es el reproductor completo dentro de la terminal (Linux): música local, YouTube Music, cola, ecualizador, letras y portadas. Comparte ajustes, skin y sesión de YouTube con la app de escritorio.

![TUI: canciones locales con la portada en el panel Reproduciendo](screenshots/tui/local.webp)

## Instalar

- **Arch / Omarchy**: el [`PKGBUILD`](../packaging/arch/PKGBUILD) instala la TUI junto con el escritorio.
- **Cualquier Linux x64**: descarga [`musicplayer-tui-v0.1.0-linux-x86_64.tar.gz`](https://github.com/RicardoMonroy/MusicPlayer/releases/download/v0.1.0/musicplayer-tui-v0.1.0-linux-x86_64.tar.gz) y ejecuta:

  ```sh
  tar -xzf musicplayer-tui-v0.1.0-linux-x86_64.tar.gz
  install -Dm755 musicplayer-tui-v0.1.0-linux-x86_64/musicplayer-tui ~/.local/bin/musicplayer-tui
  ```

Necesita `mpv` (libmpv). Para YouTube Music también necesita `yt-dlp` reciente y un runtime de JavaScript (`deno` o `nodejs`): ver [Conectar tu cuenta de YouTube Music](youtube.md#antes-de-empezar).

La terminal debe tener al menos 100 columnas para mostrar el panel lateral. Las portadas se ven mejor en terminales con gráficos (foot, kitty, Ghostty, WezTerm); en las demás se dibujan con caracteres.

## Primer arranque

1. Ábrela con tu carpeta de música (solo la primera vez; luego la recuerda):

   ```sh
   musicplayer-tui ~/Música
   ```

   Si ya elegiste una carpeta en la app de escritorio, basta con `musicplayer-tui`.
2. Pulsa `?` (o `F1`) en cualquier momento para ver todos los atajos.
3. Pulsa `q` para salir.

La pantalla tiene cuatro zonas:

- **Secciones** (izquierda): Local, YouTube Music y General. Cada una tiene un número: pulsa `1`–`9` o `0` para ir directo.
- **Lista** (centro): canciones, álbumes, resultados o la cola.
- **Reproduciendo** (derecha): portada, datos de la canción y letra. `i` lo muestra u oculta.
- **Controles** (abajo): progreso, botones y volumen. También funcionan con el ratón.

## Tutorial: tu música local

1. Pulsa `2` para ver los **Álbumes** (o `1` Canciones, `3` Artistas, `4` Carpetas).
2. Muévete con `↑`/`↓` (o `k`/`j`), `PgUp`/`PgDn`, `g`/`G` para la primera/última fila.
3. `Enter` abre un álbum; dentro, `Enter` sobre una canción la reproduce con el resto del álbum. `p` reproduce el álbum completo y `s` lo mezcla.
4. `o` cambia el orden de la vista. `/` busca en tu biblioteca (`5` abre la búsqueda local).
5. `Esc` (o `Backspace`) vuelve atrás.

![TUI: vista de álbumes](screenshots/tui/albumes.webp)

Durante la reproducción:

| Tecla | Acción |
|---|---|
| `Espacio` | Pausar / continuar |
| `n` / `p` | Siguiente / anterior |
| `←` / `→` | Retroceder / adelantar 5 s |
| `+` / `-` | Subir / bajar volumen |

## Tutorial: YouTube Music

1. Pulsa `7` (**Buscar**), luego `/`, escribe tu búsqueda y pulsa `Enter`.
2. Los resultados salen en columnas: canciones, artistas, álbumes y playlists. Cambia de columna con `Tab` / `⇧Tab`.
3. `Enter` reproduce la canción o abre el artista, álbum o playlist. En una colección abierta, `p` la reproduce completa.
4. `6` (**Inicio**) muestra tus recomendaciones; `r` las recarga.
5. `8` (**Mi biblioteca**) muestra tus playlists y "Me gusta" si conectaste tu cuenta.

![TUI: búsqueda en YouTube Music con el tema Hacker y la portada en píxeles](screenshots/tui/youtube.webp)

Navegación como en YouTube Music, desde la cola o la canción actual:

- `a` abre la página del **artista**.
- `d` abre el **disco** (álbum).
- `y` copia la **URL del álbum** (`https://music.youtube.com/playlist?list=OLAK5uy_…`), lista para un descargador basado en yt-dlp.

> **Cuenta de YouTube**: la TUI no tiene pantalla de inicio de sesión. Usa la sesión que conectas en la app de escritorio del mismo equipo. Sigue [Conectar tu cuenta de YouTube Music](youtube.md) y reinicia la TUI.

## Cola

Pulsa `9`. Muestra lo que va a sonar. `Enter` salta a una canción; `a`, `d` e `y` funcionan sobre la fila seleccionada.

![TUI: cola de reproducción](screenshots/tui/cola.webp)

## Ecualizador

Pulsa `0`. Es el mismo ecualizador de 10 bandas del escritorio: los cambios se comparten.

| Tecla | Acción |
|---|---|
| `←` / `→` | Elegir banda o preamplificador |
| `↑` / `↓` | ±0.5 dB (con `⇧`, ±2 dB) |
| `0` | Poner la banda a 0 dB |
| `o` | Activar / desactivar |
| `p` / `P` | Preajuste siguiente / anterior |

![TUI: ecualizador](screenshots/tui/ecualizador.webp)

## Letra, portada y temas

| Tecla | Acción |
|---|---|
| `l` | Mostrar / ocultar la letra |
| `T` | Traducir la letra al español |
| `c` | Portada en píxeles o normal |
| `[` / `]` | Panel lateral más estrecho / más ancho |
| `t` | Cambiar tema |

Los temas son las mismas skins del escritorio (MusicPlayer, Moderno, Minimalista, Clásica, Casete, Vinilo, iPod, Windows 95, Hacker, Análogo). El tema elegido se guarda como la skin del escritorio: ambas apps usan la misma.

| Casete | iPod |
|---|---|
| ![TUI con el tema Casete](screenshots/tui/tema-cassette.webp) | ![TUI con el tema iPod](screenshots/tui/tema-ipod.webp) |

## Ayuda

`?` o `F1` abre la lista completa de atajos; se desplaza con `↑`/`↓` y se cierra con `Esc`.

![TUI: ayuda](screenshots/tui/ayuda.webp)
