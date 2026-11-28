<p align="center">
  <img src="assets/readme/hero.svg" alt="Solace: la terminal para trabajar con varios agentes de IA a la vez" width="100%">
</p>

<p align="center">
  <a href="https://github.com/angeldqr/solace/releases/latest"><img alt="Última versión" src="https://img.shields.io/github/v/release/angeldqr/solace?style=for-the-badge&color=cba6f7&labelColor=1e1e2e"></a>
  <a href="LICENSE"><img alt="Licencia Apache-2.0" src="https://img.shields.io/badge/licencia-Apache--2.0-89b4fa?style=for-the-badge&labelColor=1e1e2e"></a>
  <img alt="Windows, macOS y Linux" src="https://img.shields.io/badge/sistemas-Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-a6e3a1?style=for-the-badge&labelColor=1e1e2e">
  <a href="https://github.com/angeldqr/solace/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/angeldqr/solace/ci.yml?branch=main&style=for-the-badge&label=CI&labelColor=1e1e2e"></a>
  <img alt="En desarrollo" src="https://img.shields.io/badge/estado-en%20desarrollo-f9e2af?style=for-the-badge&labelColor=1e1e2e">
</p>

<p align="center">
  <b>Español</b> · <a href="README.en.md">English</a>
</p>

<p align="center">
  <img src="assets/readme/hero.gif" alt="Solace mostrando a Claude Code trabajando, a Codex pidiendo un permiso y a otros agentes en la barra lateral" width="900">
</p>

Solace es una terminal de escritorio para trabajar con agentes de programación de IA. Agrupa tus terminales por proyecto, **entiende lo que hace cada agente** (trabajando, te necesita, terminó, cuánto contexto lleva, cuánto te queda de tus límites) y deja que un agente **reparta trabajo entre otros en paralelo**, cada uno en su propia rama de git.

Funciona con Claude Code, Codex, Antigravity CLI, OpenCode, Kimi Code, Qwen Code, Copilot, Cursor Agent y Amp, en Windows, macOS (Apple Silicon) y Linux.

> [!NOTE]
> Solace sigue en desarrollo activo. Ya se usa a diario, pero puede tener errores. Si encuentras uno, [cuéntanoslo](#reportar-un-bug-o-sugerir-algo).

<p align="center">
  <img src="assets/readme/shot-main.png" alt="Solace con tres agentes en un proyecto: Claude Code trabajando, Codex pidiendo permiso y Antigravity listo" width="900">
</p>

<img src="assets/readme/divider-funciones.svg" alt="Funciones" width="100%">

- **Estado de cada agente, de un vistazo.** La barra lateral agrupa a tus agentes en *Te necesita*, *Terminó*, *Trabajando* e *Inactivo*, con un anillo del contexto que lleva cada uno. Si no lo estás mirando, recibes una notificación y un sonido cuando te necesita.
- **Muchos agentes, una sola terminal.** Espacios por proyecto, pestañas y paneles divididos. El menú **+** abre un agente cualquiera con un clic.
- **Solace Tasks.** Tu agente divide el trabajo en N tareas y lanza un agente por cada una, con su propia rama y carpeta. Los tests, el lint y el typecheck se corren antes de dar una tarea por terminada, y si dos tareas tocan los mismos archivos te avisa a tiempo.
- **Revisión cruzada.** Después, los agentes pueden revisar las ramas de otros: Codex revisa lo de Claude y al revés. Nada se fusiona sin que tú lo pidas.
- **Relevo entre CLIs.** ¿Se acaba tu límite de Claude? El botón ⇄ pasa el trabajo a otro agente, en la misma carpeta, con una nota de dónde quedó.
- **Uso y contexto.** Tus límites de Claude de 5 horas y semanal, los de Codex, los tokens de hoy y el contexto de cada sesión.
- **Archivos y cambios.** Visor integrado de Markdown, código e imágenes; diferencias con color y *Antes / Después* para imágenes.
- **Sin telemetría.** Solace no envía datos de uso. Lo único que hace por su cuenta es buscar actualizaciones en GitHub (puedes apagarlo).

<p align="center">
  <img src="assets/readme/shot-cambios.png" alt="El panel de cambios con la diferencia de un archivo en colores" width="900">
</p>

<img src="assets/readme/divider-tasks.svg" alt="Solace Tasks" width="100%">

Dile a tu agente, con tus palabras, algo como:

> *"Tengo estas 4 tareas: (1) arregla la redirección del login, (2) mejora los mensajes de error, (3) añade tests al parser de fechas, (4) actualiza el README. Repártelas en paralelo con Solace."*

Tu agente lanza un agente por tarea, y tú los ves trabajar en la barra lateral:

<p align="center">
  <img src="assets/readme/flow-tasks.svg" alt="Un agente líder reparte tareas a varios agentes, cada uno con su rama; Solace verifica y los agentes se revisan entre sí; tú decides la fusión" width="100%">
</p>

<p align="center">
  <img src="assets/readme/shot-tasks.png" alt="Cuatro tareas en paralelo: dos terminadas con las comprobaciones en verde, una con las comprobaciones fallidas y una en curso; dos de ellas marcadas por tocar los mismos archivos" width="900">
</p>

El comando que lo hace posible lo usa tu agente (o tú) desde cualquier terminal de Solace:

```sh
solace tasks start <<'EOF'
[
  {"title": "Corregir la redirección del login", "prompt": "En src/auth/login.ts la redirección ignora ?next=. Corrígelo y añade un test."},
  {"title": "Tests del parser de fechas", "prompt": "Añade tests a src/date.ts.", "kind": "codex"}
]
EOF
solace tasks wait
```

> [!TIP]
> Dentro de Solace pulsa **F1** para abrir la guía completa, con cada comando explicado y frases de ejemplo para pedirle cosas a tu agente.

<img src="assets/readme/divider-integraciones.svg" alt="Integraciones" width="100%">

Un interruptor por CLI en *Ajustes > Agentes*. Con él, cada agente le dice a Solace exactamente qué está haciendo y aprende a usar el comando `solace`:

| CLI | Cómo informa a Solace | Qué ganas |
| --- | --- | --- |
| Claude Code | Hooks y línea de estado | Estado exacto, contexto y tus límites de 5 h y semanal |
| Codex | Hooks | Estado exacto, incluso cuando pide aprobación |
| Antigravity CLI | Línea de estado | Estado exacto y contexto |
| Kimi Code | Hooks | Estado exacto, incluidos los permisos |
| OpenCode | La pantalla | Estado y contexto leídos de su pantalla |

Tu configuración se respeta: Solace solo añade lo suyo, guarda una copia antes del primer cambio y lo deja como estaba al apagar el interruptor.

<p align="center">
  <img src="assets/readme/shot-integraciones.png" alt="Ajustes de agentes con un interruptor por CLI" width="900">
</p>

<p align="center">
  <img src="assets/readme/discord-card.svg" alt="Ilustración de la actividad de Discord: Jugando Solace, Programando con Claude Code" width="460">
</p>

La actividad en **Discord** (opcional) muestra qué agente usas, por ejemplo *"Programando con Claude Code"*, y nunca carpetas ni nombres de proyecto.

<img src="assets/readme/divider-temas.svg" alt="Personalización" width="100%">

Trece familias de temas con su propia paleta de terminal: Solace, Graphite, Grove, Ember, **Catppuccin**, **Rosé Pine**, Tokyo Night, Kanagawa, Everforest, Flexoki, GitHub, Nord y Dracula. Color de acento, tipografías (Inter y JetBrains Mono), CSS propio y un editor de temas, o importa uno de VS Code.

<p align="center">
  <img src="assets/readme/shot-temas.png" alt="Ajustes de apariencia con los temas disponibles" width="900">
</p>

<table>
  <tr>
    <td width="50%"><img src="assets/readme/shot-ayuda.png" alt="La guía integrada, con capítulos y ejemplos"></td>
    <td width="50%"><img src="assets/readme/shot-uso.png" alt="El medidor de uso con los límites de Claude y el contexto de cada sesión" height="420"></td>
  </tr>
  <tr>
    <td align="center"><sub>Guía integrada (F1)</sub></td>
    <td align="center"><sub>Límites y contexto de cada sesión</sub></td>
  </tr>
</table>

<img src="assets/readme/divider-instalar.svg" alt="Instalación" width="100%">

Descarga el instalador desde [GitHub Releases](https://github.com/angeldqr/solace/releases/latest):

| Sistema | Archivo |
| --- | --- |
| Windows 10/11 | `.exe` o `.msi` |
| macOS 11+ (Apple Silicon) | `.dmg` |
| Linux (x86_64) | `.AppImage` o `.deb` |

Primer uso:

1. Abre tu proyecto con **+** junto a *Espacios*.
2. Abre un agente con la flecha junto al **+** de las pestañas.
3. En *Ajustes > Agentes*, activa la integración de los CLIs que uses.

> [!NOTE]
> La app de macOS no está notarizada: la primera vez, haz clic derecho y elige **Abrir**, o ejecuta `xattr -dr com.apple.quarantine /Applications/Solace.app`. En Linux solo el AppImage se actualiza solo. Los instaladores de Windows aún no están firmados ([detalles](docs/code-signing.md)).

<details>
<summary><b>Compilar desde el código</b></summary>

Requisitos: Rust (estable, fijado en `rust-toolchain.toml`; MSVC en Windows), Node 24+, pnpm 10 y los [requisitos de Tauri](https://tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm tauri dev      # ejecuta la app
pnpm tauri build    # genera los instaladores
pnpm test           # pruebas de la interfaz
cargo test --workspace
pnpm lint
```

El código se divide en `crates/solace-core` (dominio), `crates/solace-infra`, `crates/solace-cli` (el comando `solace`), `src-tauri` (la app de escritorio) y `src` (la interfaz en React).

</details>

<img src="assets/readme/divider-estado.svg" alt="Estado del proyecto" width="100%">

> [!IMPORTANT]
> **Solace está en desarrollo.** Se publican versiones nuevas con frecuencia y algunas cosas todavía son rústicas. Probamos las integraciones con cada CLI, pero estos se actualizan a menudo y alguna puede dejar de funcionar. Tu opinión es lo que más ayuda a mejorarlo.

Las novedades de cada versión están en [CHANGELOG.md](CHANGELOG.md).

<img src="assets/readme/divider-reportar.svg" alt="Reportar un bug o sugerir algo" width="100%">

¿Algo no funciona o se te ocurre algo mejor? Cuéntanoslo con un formulario de GitHub (hace falta una cuenta de GitHub):

<p align="center">
  <a href="https://github.com/angeldqr/solace/issues/new?template=bug.yml"><img alt="Reportar un bug" src="https://img.shields.io/badge/Reportar%20un%20bug-f38ba8?style=for-the-badge&labelColor=1e1e2e"></a>
  <a href="https://github.com/angeldqr/solace/issues/new?template=mejora.yml"><img alt="Sugerir una mejora" src="https://img.shields.io/badge/Sugerir%20una%20mejora-a6e3a1?style=for-the-badge&labelColor=1e1e2e"></a>
</p>

- Antes de abrir uno, mira si ya existe en los [issues](https://github.com/angeldqr/solace/issues).
- Incluye la versión de Solace (*Ajustes > Acerca de*), tu sistema y los pasos para reproducirlo. Los registros están en *Ajustes > Acerca de > Abrir carpeta de registros*.
- **No pegues** claves, tokens, correos ni rutas personales en un issue público.
- ¿Quieres proponer un cambio de código? Abre un *pull request* hacia `develop`.

## Privacidad y licencia

Solace no tiene telemetría. Sus únicas peticiones propias son las búsquedas y descargas de actualizaciones en GitHub Releases (se apagan en *Ajustes > Acerca de*). La actividad de Discord solo se comunica con Discord mientras esté abierto. Los agentes que ejecutes siguen sus propias políticas de privacidad.

Licenciado bajo [Apache-2.0](LICENSE).
