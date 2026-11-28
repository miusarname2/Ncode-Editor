# Ncode

Editor de código de escritorio con interfaz inspirada en **Xcode**, pensado para escribir proyectos **SwiftUI**. Está hecho en **Rust** con [`iced`](https://iced.rs) 0.14, es nativo y no usa Electron.

> **Estado:** prototipo en desarrollo (`v0.1.0`). La interfaz y el editor ya son usables; el *build* de proyectos Xcode, el autocompletado y la vista previa real de SwiftUI todavía **no** están implementados (ver [Limitaciones](#limitaciones-conocidas)).

---

## Características

**Editor**
- Resaltado de sintaxis propio para Swift con paleta *Xcode Dark* (strings multilínea `"""`, interpolación `\(...)`, closures `$0`, `@atributos` y `#macros`). Otros lenguajes usan `syntect`.
- Números de línea sincronizados con el scroll.
- Una pestaña por archivo, con su propio buffer y su propio historial de deshacer/rehacer.
- Auto-indentado, `Tab` / `Shift+Tab` y auto-cierre de pares.
- Buscar y reemplazar en el archivo, ir a línea, y buscar/reemplazar en todo el proyecto.
- Confirmación al cerrar pestañas o la ventana con cambios sin guardar.
- Snippets de SwiftUI desde el menú contextual (*Insert SwiftUI View*, *Insert #Preview*).

**Proyecto**
- Asistente para crear proyectos nuevos (plantillas de App, Game, Framework, etc.) que genera la estructura `.xcodeproj` en disco.
- Abrir carpetas o archivos, proyectos recientes y clonado de repositorios Git con progreso en tiempo real (también desde repos públicos de un usuario de GitHub).
- Navegador lateral con filtro, *Open Quickly* y marcadores.
- Edición básica del `project.pbxproj`: bundle id, deployment target, versión y número de build.

**Herramientas**
- Terminal integrada con salida en vivo.
- Botón *Run* que detecta el comando según el proyecto (`cargo run`, `npm start`, `swift run`, `python`, `node`, `sh`).
- Estado de Git en el árbol de archivos, con *commit* y *push*.
- Panel de vista previa (canvas) para archivos SwiftUI (ver limitaciones).

**Ventana**
- Barra de título propia sin decoraciones del sistema, esquinas redondeadas y sombra en Windows.

---

## Requisitos

- [Rust](https://rustup.rs) con soporte para la edición **2024** (Rust 1.85 o superior).
- `git` en el `PATH` (clonado y estado de Git) y `curl` (lista de repositorios de GitHub).
- Una GPU/driver compatible con `wgpu` (el que usa `iced`).
- Para compilar y ejecutar proyectos de Apple: **macOS con Xcode** (previsto, aún no integrado).

## Instalación y ejecución

```bash
git clone <URL-DEL-REPOSITORIO> ncode
cd ncode
cargo run --release
```

Para generar solo el binario: `cargo build --release` (queda en `target/release/ncode`).

---

## Atajos de teclado

Usa `Ctrl` en Windows/Linux y `Cmd` en macOS.

| Atajo | Acción |
|---|---|
| `Ctrl+S` | Guardar |
| `Ctrl+F` | Buscar / reemplazar en el archivo |
| `Ctrl+G` | Ir a línea |
| `Ctrl+Z` / `Ctrl+Shift+Z` / `Ctrl+Y` | Deshacer / rehacer |
| `Ctrl+/` | Comentar / descomentar |
| `Ctrl+D` | Duplicar línea o selección |
| `Ctrl+B` | Mostrar/ocultar barra lateral |
| `Ctrl+J` o `` Ctrl+` `` | Mostrar/ocultar terminal |
| `Ctrl+W` | Cerrar pestaña |
| `Ctrl+P` o `Ctrl+Shift+O` | Open Quickly |
| `Tab` / `Shift+Tab` | Indentar / des-indentar |
| `Esc` | Cerrar paneles |

También hay menú contextual con clic derecho sobre el editor.

---

## Estructura del proyecto

```
src/
├── main.rs              # Punto de entrada y configuración de la ventana
├── app.rs               # Estado global, mensajes y lógica (update)
├── theme.rs             # Colores, fuentes y estilos
├── assets.rs            # Iconos SVG e ícono de la ventana
├── templates.rs         # Plantillas del asistente de proyectos
├── services/
│   ├── dialogs.rs       # Selectores de archivos/carpetas (rfd)
│   ├── git.rs           # Clonado y consulta a la API de GitHub
│   ├── highlighter.rs   # Resaltado de Swift + fallback syntect
│   ├── project_gen.rs   # Generación de proyectos Xcode en disco
│   └── terminal.rs      # Ejecución de comandos, git status y pbxproj
└── views/
    ├── welcome.rs       # Pantalla de bienvenida
    ├── clone_dialog.rs  # Diálogo de clonado
    ├── project_wizard.rs# Asistente de nuevo proyecto
    ├── components.rs    # Componentes compartidos
    └── ide/workspace.rs # Espacio de trabajo principal (editor, panel, canvas)
```

Arquitectura: patrón *Elm* de `iced` (`State` → `Message` → `update` → `view`).

---

## Limitaciones conocidas

- **La vista previa (canvas) es una maqueta**: muestra un simulador de iPhone, pero **no renderiza** tu vista SwiftUI. Apple no ofrece una API pública para previews fuera de Xcode.
- **Run no compila proyectos `.xcodeproj`**: solo reconoce `Cargo.toml`, `package.json`, `Package.swift` y scripts sueltos. Falta la integración con `xcodebuild` y `xcrun simctl`.
- **Sin autocompletado ni errores en línea** (falta cliente SourceKit-LSP) y sin panel de *Issues*.
- Los archivos nuevos que crees **no se añaden automáticamente al target** del `project.pbxproj`.
- Las pestañas de ajustes del proyecto (*Signing*, *Build Settings*, etc.) son en gran parte interfaz sin datos reales.
- Aún no hay barra de menús (*File*, *Edit*, *View*...), depuración ni ajustes de usuario.
- Probado principalmente en Windows; el soporte en macOS y Linux no está verificado.

## Hoja de ruta

- [ ] Barra de menús estilo Xcode
- [ ] Build y Run reales con `xcodebuild` y el simulador
- [ ] Panel de Issues con errores parseados
- [ ] Cliente SourceKit-LSP
- [ ] Gestión real de archivos dentro del `.xcodeproj`
- [ ] Resaltado con tree-sitter
- [ ] Detección de cambios externos en disco y ajustes de usuario

---

## Tecnologías

- [Rust](https://www.rust-lang.org) (edición 2024)
- [`iced`](https://iced.rs) 0.14 (interfaz) con `svg`, `highlighter` y `advanced`
- [`rfd`](https://github.com/PolyMeilex/rfd) 0.18 (diálogos nativos de archivos)

## Licencia

Por definir. Añade un archivo `LICENSE` (por ejemplo MIT o Apache-2.0) antes de publicar el repositorio.
