# Ncode

Editor de código de escritorio con interfaz inspirada en **Xcode**, pensado para escribir proyectos **SwiftUI**. Está hecho en **Rust** con [`iced`](https://iced.rs) 0.14, es nativo y no usa Electron.

> **Estado:** prototipo en desarrollo (`v0.1.0 beta`). El editor, la detección de proyectos, la barra superior con menú desplegable y el simulador SwiftUI interactivo (parser/renderer propio aproximado) ya son usables; el *build* nativo de `.xcodeproj` con `xcodebuild` y el autocompletado LSP todavía están en desarrollo (ver [Limitaciones](#limitaciones-conocidas)).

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
- Pantalla de bienvenida renovada en dos paneles con lista de recientes y acceso directo a crear, clonar o abrir proyectos.
- Detección automática del tipo de proyecto (`XcodeWorkspace`, `XcodeProject`, `SwiftPackage`, `Angular`, `Next.js`, `Node`, `Rust`, `Python` o carpeta local) y detección de uso de `SwiftUI`.
- Asistente para crear proyectos nuevos (plantillas de App, Game, Framework, etc.) que genera la estructura `.xcodeproj` en disco.
- Clonado de repositorios Git con progreso en tiempo real (también desde repos públicos de un usuario de GitHub).
- Navegador lateral translúcido con filtro, búsqueda en el proyecto, marcadores, historial de commits y panel de Issues.
- Edición básica del `project.pbxproj`: bundle id, deployment target, versión y número de build.

**Interfaz y Barra Superior**
- Barra superior unificada inspirada en IntelliJ IDEA / Android Studio New UI combinada con la línea visual de Xcode: menú hamburguesa de 4 líneas desplegable (`Ncode`, `File`, `Edit`, `View`, `Find`, `Navigate`, `Editor`, `Product`, `Debug`, `Integrate`, `Window`, `Help`), selector de proyecto/rama, selector de dispositivo destino / comando Run, controles `▶` / `■`, píldora central de estado y acceso rápido a búsqueda, terminal y preview.
- Verificación automática de instalación de Swift al iniciar con aviso compacto e enlace directo de descarga.

**Herramientas y Preview SwiftUI**
- **Simulador SwiftUI interactivo en vivo** con parser y renderizador propios (`lexer → parser → ViewNode IR → iced`): soporta `VStack`, `HStack`, `ZStack`, `ScrollView`, `NavigationStack`, `Form`/`List`/`Section`, `LazyVGrid`, `ForEach` (rangos y arrays de structs), `Color`, `RoundedRectangle`, `Text`, `Image(systemName:)`, modificadores (`.padding`, `.background`, `.fill`, `.cornerRadius`, `.overlay`, `.shadow`, `.stroke`, `.foregroundStyle` con colores semánticos) y controles interactivos (`TextField`, `Toggle`, `Button`).
- Selector de dispositivos Apple reales (`iPhone SE (3rd gen)`, `iPhone 15`, `iPhone 15 Pro`, `iPhone 15 Pro Max`, `iPhone 16 Pro`, `iPhone 16 Pro Max`, `iPad (10th gen)`, `iPad Pro 11"`, `iPad Pro 13"`) con barra de estado iOS, Dynamic Island / botón Home y alternancia de modo **Dark / Light** en el canvas.
- Terminal integrada estilo oscuro con pestañas (*Problems*, *Output*, *Debug Console*, *Terminal*).
- Botón *Run* que detecta el comando según el proyecto (`ng serve`, `npm run dev`, `npm start`, `cargo run`, `swift run`, `python`).
- Estado de Git en el árbol de archivos, con inicialización, *commit* y *push*.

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

> **Nota en Windows:** si al ejecutar `cargo run` desde PowerShell aparece `linker 'link.exe' not found`, ejecuta desde *Developer PowerShell for VS* o carga primero el entorno de Visual Studio C++ (`vcvars64.bat`).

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
│   ├── devices.rs       # Perfiles de dispositivos Apple para el simulador
│   ├── dialogs.rs       # Selectores de archivos/carpetas (rfd)
│   ├── git.rs           # Clonado y consulta a la API de GitHub
│   ├── highlighter.rs   # Resaltado de Swift + fallback syntect
│   ├── project_gen.rs   # Generación de proyectos Xcode en disco
│   ├── project_kind.rs  # Detección de tipo de proyecto y SwiftUI
│   ├── swift_env.rs     # Verificación de instalación de Swift al iniciar
│   ├── terminal.rs      # Ejecución de comandos, git status, issues y pbxproj
│   └── swiftui/         # Motor de preview SwiftUI (lexer, IR, parser, render)
└── views/
    ├── welcome.rs       # Pantalla de bienvenida
    ├── clone_dialog.rs  # Diálogo de clonado
    ├── project_wizard.rs# Asistente de nuevo proyecto
    ├── components.rs    # Componentes compartidos (empty_state, controles)
    └── ide/
        ├── menu_bar.rs  # Barra de menú desplegable estilo IntelliJ / Xcode
        └── workspace.rs # Espacio de trabajo principal (editor, canvas, terminal)
```

Arquitectura: patrón *Elm* de `iced` (`State` → `Message` → `update` → `view`).

---

## Limitaciones conocidas

- **La vista previa (canvas) es una aproximación propia**: el motor `swiftui/` parsea y renderiza un subconjunto amplio de vistas, modificadores y controles interactivos directamente en `iced`, pero no compila ni ejecuta el código Swift real con el compilador de Apple.
- **Run no compila proyectos `.xcodeproj`**: ejecuta `swift run` en `Package.swift`, además de `Cargo.toml`, `package.json` (Angular/Next.js/Node) y `Python`. Falta la integración nativa con `xcodebuild` y `xcrun simctl` en macOS.
- **Sin autocompletado ni diagnósticos semánticos en línea** (falta cliente SourceKit-LSP).
- Los archivos nuevos que crees **no se añaden automáticamente al target** del `project.pbxproj`.
- Algunas pestañas de ajustes del proyecto (*Signing*, *Build Settings*, etc.) y acciones avanzadas del menú son placeholders.
- Probado principalmente en Windows; el soporte en macOS y Linux no está verificado.

## Hoja de ruta

- [x] Barra superior unificada con menú desplegable
- [x] Detección de tipo de proyecto y verificación de Swift al iniciar
- [x] Motor de preview SwiftUI aproximado con perfiles de iPhone/iPad y controles interactivos
- [ ] Build y Run reales con `xcodebuild` y el simulador de macOS
- [ ] Cliente SourceKit-LSP (autocompletado y errores en línea)
- [ ] Gestión real de archivos dentro del `.xcodeproj`
- [ ] Resaltado con tree-sitter
- [ ] Detección de cambios externos en disco y ajustes de usuario

---

## Tecnologías

- [Rust](https://www.rust-lang.org) (edición 2024)
- [`iced`](https://iced.rs) 0.14 (interfaz) con `svg`, `highlighter` y `advanced`
- [`rfd`](https://github.com/PolyMeilex/rfd) 0.18 (diálogos nativos de archivos)

## Licencia

Este proyecto se distribuye bajo la **MIT License** — consulta el archivo [`LICENSE`](LICENSE) para más detalles.

Copyright © 2026 Oscar M Alvarez G.
